use anyhow::{ensure, Result};
use serde::Serialize;
use std::{
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

pub static PARTIAL: AtomicBool = AtomicBool::new(false);
pub static CANCEL: AtomicBool = AtomicBool::new(false);
pub const MEMORY: u64 = 4 * 1024 * 1024 * 1024;
pub const FREE: u64 = 2 * 1024 * 1024 * 1024;

pub fn check(now: Instant, end: Instant, cancelled: bool) -> Result<Duration> {
    ensure!(!cancelled, "cancelled");
    ensure!(now < end, "deadline");
    Ok(end - now)
}
pub fn gate(end: Instant) -> Result<Duration> {
    check(Instant::now(), end, CANCEL.load(Ordering::SeqCst))
}
pub fn budget(rss: Option<u64>, available: Option<u64>) -> Result<()> {
    ensure!(
        rss.is_some_and(|n| n > 0 && n < MEMORY) && available.is_some_and(|n| n >= FREE),
        "measurement or memory stop"
    );
    Ok(())
}

#[derive(Debug, Serialize)]
pub struct Cleanup {
    pub initial_members: Option<usize>,
    pub forced: bool,
    pub exited: bool,
    pub exit_code: Option<i32>,
    pub remaining: Option<usize>,
    pub listener_released: Option<bool>,
    pub closed: bool,
    pub deadline_exceeded: bool,
}
impl Cleanup {
    pub fn confirmed(&self) -> bool {
        self.exited
            && self.initial_members.is_some()
            && (self.exit_code == Some(0) || (self.forced && self.exit_code == Some(1)))
            && self.remaining == Some(0)
            && self.listener_released == Some(true)
            && self.closed
            && !self.deadline_exceeded
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deadline_and_cancel_fences() {
        let end = Instant::now() + Duration::from_secs(2);
        let earlier = end - Duration::from_nanos(1);
        assert!(check(earlier, end, false).is_ok());
        for now in [end, end + Duration::from_nanos(1)] {
            assert!(check(now, end, false).is_err())
        }
        assert!(check(earlier, end, true).is_err());
        let mut c = Cleanup {
            initial_members: Some(0),
            forced: false,
            exited: true,
            exit_code: Some(0),
            remaining: Some(0),
            listener_released: Some(true),
            closed: true,
            deadline_exceeded: false,
        };
        assert!(c.confirmed());
        c.exit_code = Some(2);
        assert!(!c.confirmed());
        c.initial_members = Some(1);
        c.forced = true;
        assert!(!c.confirmed());
        c.exit_code = Some(1);
        c.initial_members = None;
        assert!(!c.confirmed());
        c.initial_members = Some(1);
        assert!(c.confirmed());
        c.remaining = Some(1);
        assert!(!c.confirmed());
        c.remaining = None;
        assert!(!c.confirmed());
        c.remaining = Some(0);
        c.listener_released = None;
        assert!(!c.confirmed());
        c.listener_released = Some(true);
        c.deadline_exceeded = true;
        assert!(!c.confirmed());
    }
    #[test]
    fn measurement_stops() {
        budget(Some(MEMORY - 1), Some(FREE)).unwrap();
        for (memory, free) in [
            (None, Some(FREE)),
            (Some(1), None),
            (Some(MEMORY), Some(FREE)),
            (Some(1), Some(FREE - 1)),
        ] {
            assert!(budget(memory, free).is_err());
        }
    }
}
