#![allow(dead_code)]

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use agentic_core::scheduler::ClockPort;

#[derive(Clone, Default)]
pub struct FakeClock {
    pub now: Arc<AtomicU64>,
    pub offset: i64,
}

impl FakeClock {
    pub fn at(now: u64, offset: i64) -> Self {
        Self {
            now: Arc::new(AtomicU64::new(now)),
            offset,
        }
    }

    pub fn set(&self, now: u64) {
        self.now.store(now, Ordering::SeqCst);
    }
}

impl ClockPort for FakeClock {
    fn now_unix(&self) -> u64 {
        self.now.load(Ordering::SeqCst)
    }

    fn utc_offset_secs(&self) -> i64 {
        self.offset
    }
}
