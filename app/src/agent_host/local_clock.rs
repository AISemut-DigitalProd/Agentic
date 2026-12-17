use agentic_core::scheduler::{ClockPort, UtcClock};
use gtk::glib::DateTime;

const MICROS_PER_SEC: i64 = 1_000_000;

#[derive(Debug, Clone, Copy, Default)]
pub struct LocalClock;

impl ClockPort for LocalClock {
    fn now_unix(&self) -> u64 {
        UtcClock.now_unix()
    }

    fn utc_offset_secs(&self) -> i64 {
        DateTime::now_local()
            .map(|now| now.utc_offset().as_microseconds() / MICROS_PER_SEC)
            .unwrap_or_default()
    }
}
