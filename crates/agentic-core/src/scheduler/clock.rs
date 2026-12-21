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

#[derive(Debug, Clone, Copy)]
pub struct FixedOffsetClock {
    offset_secs: i64,
}

impl FixedOffsetClock {
    pub fn new(offset_secs: i64) -> Self {
        Self { offset_secs }
    }
}

impl ClockPort for FixedOffsetClock {
    fn now_unix(&self) -> u64 {
        UtcClock.now_unix()
    }

    fn utc_offset_secs(&self) -> i64 {
        self.offset_secs
    }
}
