use std::time::{SystemTime, UNIX_EPOCH};

pub trait ClockPort: Send + Sync {
    fn now_unix(&self) -> u64;

    fn utc_offset_secs(&self) -> i64 {
        0
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct UtcClock;

impl ClockPort for UtcClock {
    fn now_unix(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_secs())
            .unwrap_or_default()
    }
}
