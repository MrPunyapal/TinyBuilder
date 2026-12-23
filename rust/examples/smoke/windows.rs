//! Same suspended spawn, Job and TCP table checks as the native product.
// Include the unchanged source privately to keep raw handle access in this lab.
include!("../../src/process_windows.rs");
use super::policy::{budget, Cleanup, CANCEL};
use serde::Serialize;
use std::{
    collections::BTreeMap,
    sync::atomic::Ordering,
    thread,
    time::{Duration, Instant},
};

#[repr(C)]
#[derive(Default)]
struct Pids {
    assigned: u32,
    listed: u32,
    ids: [usize; 32],
}
#[repr(C)]
#[derive(Default)]
struct Counters {
    size: u32,
    faults: u32,
    peak_ws: usize,
    ws: usize,
    pools: [usize; 4],
    page: usize,
    peak_page: usize,
    private: usize,
}
#[repr(C)]
#[derive(Default)]
struct SystemMemory {
    size: u32,
    load: u32,
    total: u64,
    available: u64,
    rest: [u64; 5],
}

#[link(name = "kernel32")]
extern "system" {
    fn QueryInformationJobObject(
        job: Handle,
        class: i32,
        info: *mut c_void,
        len: u32,
        returned: *mut u32,
    ) -> i32;
    fn IsProcessInJob(process: Handle, job: Handle, ok: *mut i32) -> i32;
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> Handle;
    fn GetProcessTimes(
        process: Handle,
        created: *mut u64,
        exit: *mut u64,
        kernel: *mut u64,
        user: *mut u64,
    ) -> i32;
    fn K32GetProcessMemoryInfo(process: Handle, counters: *mut Counters, len: u32) -> i32;
    fn GlobalMemoryStatusEx(memory: *mut SystemMemory) -> i32;
    fn SetConsoleCtrlHandler(handler: extern "system" fn(u32) -> i32, add: i32) -> i32;
}
extern "system" fn cancel(event: u32) -> i32 {
    if event > 1 {
        return 0;
    }
    CANCEL.store(true, Ordering::SeqCst);
    1
}
pub fn console() -> Result<()> {
    ensure!(
        unsafe { SetConsoleCtrlHandler(cancel, 1) } != 0,
        "control handler"
    );
    Ok(())
}

impl Job {
    pub fn members(&self) -> Result<Vec<u32>> {
        let mut list = Pids::default();
        // JobObjectBasicProcessIdList. Reject truncation and unobservable membership.
        ensure!(
            unsafe {
                QueryInformationJobObject(
                    self.0,
                    3,
                    ptr::addr_of_mut!(list).cast(),
                    size_of::<Pids>() as u32,
                    ptr::null_mut(),
                )
            } != 0
                && list.assigned == list.listed
                && list.listed <= 32,
            "job members"
        );
        let mut ids = Vec::new();
        for &id in &list.ids[..list.listed as usize] {
            ensure!(id > 0 && id <= u32::MAX as usize, "invalid pid");
            ids.push(id as u32);
        }
        ids.sort_unstable();
        ensure!(ids.windows(2).all(|w| w[0] != w[1]), "duplicate pid");
        Ok(ids)
    }
}

#[derive(Default, Serialize)]
pub struct Monitor {
    samples: u64,
    peak_tree_ws: u64,
    peak_tree_private: u64,
    min_available: Option<u64>,
    processes: BTreeMap<u32, Identity>,
}
#[derive(Serialize)]
struct Identity {
    created_100ns: u64,
    first_cpu_100ns: u64,
    last_cpu_100ns: u64,
    peak_ws: u64,
    peak_private: u64,
    in_job: bool,
}
impl Monitor {
    pub fn sample(&mut self, job: &Job, child: u32) -> Result<()> {
        let before = job.members()?;
        ensure!(before.contains(&child), "missing child");
        let mut total = 0u64;
        let mut private = 0u64;
        for pid in before.iter().copied().chain([std::process::id()]) {
            let handle = ScopedHandle(unsafe { OpenProcess(0x410, 0, pid) });
            ensure!(!handle.0.is_null(), "process unavailable");
            let mut inside = 0;
            let owned = pid != std::process::id();
            ensure!(
                unsafe { IsProcessInJob(handle.0, job.0, &mut inside) } != 0
                    && (inside != 0) == owned,
                "job changed"
            );
            let (mut created, mut exit, mut kernel, mut user) = (0, 0, 0, 0);
            let mut mem = Counters {
                size: size_of::<Counters>() as u32,
                ..Default::default()
            };
            ensure!(
                unsafe {
                    GetProcessTimes(handle.0, &mut created, &mut exit, &mut kernel, &mut user)
                } != 0
                    && created != 0
                    && unsafe {
                        K32GetProcessMemoryInfo(handle.0, &mut mem, size_of::<Counters>() as u32)
                    } != 0,
                "missing process sample"
            );
            let cpu = kernel
                .checked_add(user)
                .ok_or_else(|| anyhow::anyhow!("cpu overflow"))?;
            let row = self.processes.entry(pid).or_insert(Identity {
                created_100ns: created,
                first_cpu_100ns: cpu,
                last_cpu_100ns: cpu,
                peak_ws: 0,
                peak_private: 0,
                in_job: owned,
            });
            ensure!(
                row.created_100ns == created && cpu >= row.last_cpu_100ns,
                "process identity changed"
            );
            row.last_cpu_100ns = cpu;
            row.peak_ws = row.peak_ws.max(mem.ws as u64);
            row.peak_private = row.peak_private.max(mem.private as u64);
            total = total
                .checked_add(mem.ws as u64)
                .ok_or_else(|| anyhow::anyhow!("working set overflow"))?;
            private = private
                .checked_add(mem.private as u64)
                .ok_or_else(|| anyhow::anyhow!("private overflow"))?;
        }
        ensure!(job.members()? == before, "job changed during sample");
        let available = available_memory()?;
        self.samples += 1;
        self.peak_tree_ws = self.peak_tree_ws.max(total);
        self.peak_tree_private = self.peak_tree_private.max(private);
        self.min_available = Some(self.min_available.unwrap_or(u64::MAX).min(available));
        budget(Some(total), Some(available))
    }
}

pub(super) fn available_memory() -> Result<u64> {
    let mut sys = SystemMemory {
        size: size_of::<SystemMemory>() as u32,
        ..Default::default()
    };
    ensure!(
        unsafe { GlobalMemoryStatusEx(&mut sys) } != 0,
        "available memory missing"
    );
    Ok(sys.available)
}

// Query all IPv4 listeners. A port owned by anybody keeps the gate closed.
fn released(port: u16) -> Option<bool> {
    let mut bytes = 0;
    if unsafe { GetExtendedTcpTable(ptr::null_mut(), &mut bytes, 0, 2, 3, 0) } != 122
        || !(4..=16 * 1024 * 1024).contains(&bytes)
    {
        return None;
    }
    let mut table = vec![0u32; (bytes as usize).div_ceil(4)];
    if unsafe { GetExtendedTcpTable(table.as_mut_ptr().cast(), &mut bytes, 0, 2, 3, 0) } != 0 {
        return None;
    }
    let end = 1 + 6 * table[0] as usize;
    if end > bytes as usize / 4 || end > table.len() {
        return None;
    }
    Some(
        table[1..end]
            .chunks_exact(6)
            .all(|r| r[0] != 2 || u16::from_be(r[2] as u16) != port),
    )
}

pub fn cleanup(mut job: Job, child: &mut Child, port: u16, end: Instant) -> Cleanup {
    // Still terminate our own Job on query failure, but never certify that cleanup.
    let members = job.members().ok();
    let child_in_job = members.as_ref().map(|ids| ids.contains(&child.id()));
    let initial_members = members.map(|ids| ids.len());
    let forced = initial_members != Some(0);
    // Exact child handle. Observation and stop are not atomic. A matching
    // sentinel in the intervening race cannot prove exclusive causation.
    let running_before_stop = child.try_wait().ok().map(|status| status.is_none());
    let terminated =
        !forced || unsafe { TerminateJobObject(job.0, super::policy::SUPERVISOR_EXIT as u32) } != 0;
    loop {
        let status = child.try_wait().ok().flatten();
        let exited = status.is_some();
        let remaining = job.members().ok().map(|ids| ids.len());
        let listener_released = released(port);
        if !terminated
            || (exited && remaining == Some(0) && listener_released == Some(true))
            || Instant::now() >= end
        {
            let closed = unsafe { CloseHandle(job.0) } != 0;
            if closed {
                job.0 = ptr::null_mut();
            }
            return Cleanup {
                initial_members,
                child_in_job,
                running_before_stop,
                forced,
                exited,
                exit_code: status.and_then(|s| s.code()),
                remaining,
                listener_released,
                closed: closed && terminated,
                deadline_exceeded: Instant::now() >= end,
            };
        }
        thread::sleep(Duration::from_millis(10));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        net::TcpListener,
        os::windows::process::CommandExt,
        process::{Command, Stdio},
    };
    #[test]
    fn ordinary_exit_and_foreign_listener() {
        let foreign = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = foreign.local_addr().unwrap().port();
        let deadline = Instant::now() + Duration::from_secs(6);
        let job = Job::new().unwrap();
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "tests::peer"])
            .env_remove("TB_CASE")
            .creation_flags(4)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        if let Err(e) = job.attach(&child) {
            let _ = child.kill();
            panic!("{e}");
        }
        resume_primary(&child).unwrap();
        while !job.members().unwrap().is_empty() {
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(released(port), Some(false));
        assert!(!listener_owned(child.id(), port).unwrap());
        drop(foreign);
        let result = cleanup(job, &mut child, port, deadline);
        assert!(result.confirmed() && !result.forced, "{result:?}");
    }
}
