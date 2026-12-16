use anyhow::{ensure, Result};
use std::{ffi::c_void, mem::size_of, os::windows::io::AsRawHandle, process::Child, ptr};

type Handle = *mut c_void;
#[repr(C)]
#[derive(Default)]
struct Basic {
    per_process: i64, per_job: i64, flags: u32,
    min_ws: usize, max_ws: usize, active: u32, affinity: usize,
    priority: u32, scheduling: u32,
}
#[repr(C)]
#[derive(Default)]
struct Extended {
    basic: Basic, io: [u64; 6], process_memory: usize,
    job_memory: usize, peak_process: usize, peak_job: usize,
}
#[link(name = "kernel32")]
extern "system" {
    fn CreateJobObjectW(attributes: *mut c_void, name: *const u16) -> Handle;
    fn SetInformationJobObject(job: Handle, class: i32, info: *const c_void, len: u32) -> i32;
    fn AssignProcessToJobObject(job: Handle, process: Handle) -> i32;
    fn TerminateJobObject(job: Handle, code: u32) -> i32;
    fn CloseHandle(handle: Handle) -> i32;
    fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> Handle;
    fn Thread32First(snapshot: Handle, entry: *mut ThreadEntry) -> i32;
    fn Thread32Next(snapshot: Handle, entry: *mut ThreadEntry) -> i32;
    fn OpenThread(access: u32, inherit: i32, thread_id: u32) -> Handle;
    fn GetProcessIdOfThread(thread: Handle) -> u32;
    fn GetProcessId(process: Handle) -> u32;
    fn WaitForSingleObject(handle: Handle, milliseconds: u32) -> u32;
    fn ResumeThread(thread: Handle) -> u32;
}
#[repr(C)]
struct ThreadEntry {
    size: u32, usage: u32, thread: u32, owner: u32,
    priority: i32, delta: i32, flags: u32,
}
struct ScopedHandle(Handle);
impl Drop for ScopedHandle {
    fn drop(&mut self) { unsafe { CloseHandle(self.0); } }
}
fn verify_owner(expected: u32, owner: u32, process: u32, wait: u32) -> Result<()> {
    // Only WAIT_TIMEOUT establishes that the exact child is still unsignaled.
    ensure!(expected != 0 && owner == expected && process == expected && wait == 258,
        "Suspended thread ownership uncertain");
    Ok(())
}
fn enumeration_end(error: Option<i32>) -> Result<()> {
    ensure!(error == Some(18), "Thread enumeration interrupted"); // ERROR_NO_MORE_FILES
    Ok(())
}
#[cfg(test)]
#[test]
fn ownership_fences() {
    assert!(enumeration_end(Some(18)).is_ok());
    assert!(enumeration_end(Some(5)).is_err());
    assert!(enumeration_end(None).is_err());
    verify_owner(42, 42, 42, 258).unwrap();
    for (owner, pid, wait) in [(0, 42, 258), (43, 42, 258), (42, 0, 258),
        (42, 43, 258), (42, 42, 0), (42, 42, u32::MAX)] {
        assert!(verify_owner(42, owner, pid, wait).is_err());
    }
}
pub fn resume_primary(child: &Child) -> Result<()> {
    let raw = unsafe { CreateToolhelp32Snapshot(4, 0) }; // TH32CS_SNAPTHREAD
    ensure!(raw as isize != -1, "Thread snapshot failed");
    let snapshot = ScopedHandle(raw);
    let mut entry = ThreadEntry { size: size_of::<ThreadEntry>() as u32,
        usage: 0, thread: 0, owner: 0, priority: 0, delta: 0, flags: 0 };
    ensure!(unsafe { Thread32First(snapshot.0, &mut entry) } != 0, "Thread enumeration failed");
    let mut primary = None;
    loop {
        ensure!(entry.size >= 16, "Incomplete thread identity");
        if entry.owner == child.id() {
            ensure!(primary.is_none(), "Unexpected additional suspended process thread");
            primary = Some(entry.thread);
        }
        entry.size = size_of::<ThreadEntry>() as u32;
        if unsafe { Thread32Next(snapshot.0, &mut entry) } == 0 {
            enumeration_end(std::io::Error::last_os_error().raw_os_error())?;
            break;
        }
    }
    let id = primary.ok_or_else(|| anyhow::anyhow!("Suspended primary thread unavailable"))?;
    let raw = unsafe { OpenThread(0x0002 | 0x0800, 0, id) }; // suspend/resume + limited query
    ensure!(!raw.is_null(), "Primary thread open failed");
    let thread = ScopedHandle(raw);
    let process = child.as_raw_handle();
    let owner = unsafe { GetProcessIdOfThread(thread.0) };
    let pid = unsafe { GetProcessId(process) };
    verify_owner(child.id(), owner, pid, unsafe { WaitForSingleObject(process, 0) })?;
    ensure!(unsafe { ResumeThread(thread.0) } == 1, "Primary thread resume failed");
    Ok(())
}
#[link(name = "iphlpapi")]
extern "system" {
    fn GetExtendedTcpTable(table: *mut c_void, size: *mut u32, order: i32,
        family: u32, class: u32, reserved: u32) -> u32;
}
pub fn listener_owned(pid: u32, port: u16) -> Result<bool> {
    let mut bytes = 0u32;
    let rc = unsafe { GetExtendedTcpTable(ptr::null_mut(), &mut bytes, 0, 2, 3, 0) };
    ensure!(rc == 122 && (4..=16*1024*1024).contains(&bytes), "TCP table size unavailable");
    let mut words = vec![0u32; (bytes as usize + 3) / 4];
    let rc = unsafe { GetExtendedTcpTable(words.as_mut_ptr().cast(), &mut bytes, 0, 2, 3, 0) };
    if rc == 122 { return Ok(false); }
    ensure!(rc == 0 && bytes >= 4 && bytes as usize <= words.len()*4, "TCP table unavailable");
    let count = words[0] as usize;
    ensure!(count <= (bytes as usize / 4 - 1) / 6, "Malformed TCP table");
    let address = u32::from_ne_bytes([127, 0, 0, 1]);
    let mut owned = false;
    for row in words[1..1+count*6].chunks_exact(6) {
        if row[0] != 2 || u16::from_be(row[2] as u16) != port { continue; }
        if row[1] == 0 { return Ok(false); }
        if row[1] == address {
            if owned || row[5] != pid { return Ok(false); }
            owned = true;
        }
    }
    Ok(owned)
}

pub fn connection_owned(pid:u32,server:u16,client:u16)->Result<bool>{
    let mut bytes=0u32;
    // TCP_TABLE_OWNER_PID_ALL includes the established server-side row.
    let rc=unsafe{GetExtendedTcpTable(ptr::null_mut(),&mut bytes,0,2,5,0)};
    ensure!(rc==122&&(4..=16*1024*1024).contains(&bytes),"TCP table size unavailable");
    let mut words=vec![0u32;(bytes as usize+3)/4];
    let rc=unsafe{GetExtendedTcpTable(words.as_mut_ptr().cast(),&mut bytes,0,2,5,0)};
    if rc==122{return Ok(false);}
    ensure!(rc==0&&bytes>=4&&bytes as usize<=words.len()*4,"TCP table unavailable");
    let count=words[0] as usize;
    ensure!(count<=(bytes as usize/4-1)/6,"Malformed TCP table");
    let address=u32::from_ne_bytes([127,0,0,1]);
    let mut matched=false;
    for row in words[1..1+count*6].chunks_exact(6){
        if row[0]!=5||row[1]!=address||row[3]!=address
            ||u16::from_be(row[2] as u16)!=server||u16::from_be(row[4] as u16)!=client{continue;}
        if matched||row[5]!=pid{return Ok(false);}
        matched=true;
    }
    Ok(matched)
}

pub struct Job(Handle);
impl Job {
    pub fn new() -> Result<Self> {
        let handle = unsafe { CreateJobObjectW(ptr::null_mut(), ptr::null()) };
        ensure!(!handle.is_null(), "Job creation failed");
        let job = Self(handle);
        let mut limits = Extended::default();
        limits.basic.flags = 0x2000; // KILL_ON_JOB_CLOSE
        ensure!(unsafe { SetInformationJobObject(handle, 9, &limits as *const _ as *const c_void, size_of::<Extended>() as u32) } != 0,
            "Job configuration failed");
        Ok(job)
    }
    pub fn attach(&self, child: &Child) -> Result<()> {
        // Exact process handle, while the primary thread is suspended.
        ensure!(unsafe { AssignProcessToJobObject(self.0, child.as_raw_handle()) } != 0, "Job assignment failed");
        Ok(())
    }
    pub fn terminate_and_close(&mut self) {
        if unsafe { TerminateJobObject(self.0, 1) } == 0 {
            eprintln!("Runtime job termination not confirmed; handle close will retry.");
        }
        // Closing the last job handle invokes KILL_ON_JOB_CLOSE. Do this
        // before waiting so a failed TerminateJobObject cannot hang exit.
        if unsafe { CloseHandle(self.0) } != 0 {
            self.0 = ptr::null_mut();
        } else {
            eprintln!("Runtime job handle close not confirmed.");
        }
    }
}
impl Drop for Job {
    fn drop(&mut self) {
        if !self.0.is_null() { unsafe { CloseHandle(self.0); } }
    }
}
