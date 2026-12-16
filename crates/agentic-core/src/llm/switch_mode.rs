use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SwitchMode {
    #[default]
    PriorityRoundRobin,
    RoundRobin,
    Priority,
}

impl SwitchMode {
    pub fn parse(raw: &str) -> Self {
        match raw.trim() {
            "round_robin" => Self::RoundRobin,
            "priority" => Self::Priority,
            _ => Self::PriorityRoundRobin,
        }
    }
}

#[derive(Debug, Default)]
pub struct RoundRobinCursor(AtomicUsize);

impl RoundRobinCursor {
    pub fn next(&self) -> usize {
        self.0.fetch_add(1, Ordering::SeqCst)
    }
}
