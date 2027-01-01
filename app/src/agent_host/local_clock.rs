use std::sync::Arc;

use agentic_core::scheduler::{ClockPort, UtcClock};
#[cfg(target_os = "linux")]
use gtk::glib::{DateTime, TimeZone};

#[cfg(target_os = "linux")]
const MICROS_PER_SEC: i64 = 1_000_000;

#[derive(Debug, Clone, Copy, Default)]
pub struct LocalClock;

pub fn local_clock() -> Arc<dyn ClockPort> {
    Arc::new(LocalClock)
}

#[cfg(target_os = "linux")]
fn offset_secs_in(zone: &TimeZone) -> i64 {
    DateTime::now(zone)
        .map(|now| now.utc_offset().as_microseconds() / MICROS_PER_SEC)
        .unwrap_or_default()
}

#[cfg(target_os = "macos")]
fn local_offset_secs() -> i64 {
    let now = UtcClock.now_unix() as libc::time_t;
    let mut tm = std::mem::MaybeUninit::<libc::tm>::uninit();
    unsafe {
        if libc::localtime_r(&now, tm.as_mut_ptr()).is_null() {
            return 0;
        }
        tm.assume_init().tm_gmtoff as i64
    }
}

impl ClockPort for LocalClock {
    fn now_unix(&self) -> u64 {
        UtcClock.now_unix()
    }

    #[cfg(target_os = "linux")]
    fn utc_offset_secs(&self) -> i64 {
        offset_secs_in(&TimeZone::local())
    }

    #[cfg(target_os = "macos")]
    fn utc_offset_secs(&self) -> i64 {
        local_offset_secs()
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    fn utc_offset_secs(&self) -> i64 {
        0
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    const JAKARTA_OFFSET_SECS: i64 = 7 * 3_600;

    #[test]
    fn offset_is_read_from_the_given_zone() {
        let jakarta = TimeZone::from_offset(JAKARTA_OFFSET_SECS as i32);
        assert_eq!(offset_secs_in(&jakarta), JAKARTA_OFFSET_SECS);
    }

    #[test]
    fn production_clock_uses_the_local_offset() {
        let expected = offset_secs_in(&TimeZone::local());
        assert_eq!(local_clock().utc_offset_secs(), expected);
    }
}
