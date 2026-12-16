use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use super::error_kind::ErrorKind;

pub const PERMANENT_COOLDOWN: Duration = Duration::from_secs(300);
pub const TRANSIENT_COOLDOWN: Duration = Duration::from_secs(120);
pub const TRANSIENT_FAILURE_THRESHOLD: u32 = 3;

#[derive(Debug, Clone, Default)]
struct CircuitState {
    failures: u32,
    open_until: Option<Instant>,
}

#[derive(Debug, Default)]
pub struct CircuitBreaker {
    circuits: HashMap<String, CircuitState>,
    tools_unsupported: HashSet<String>,
}

impl CircuitBreaker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_open(&self, key: &str, now: Instant) -> bool {
        self.circuits
            .get(key)
            .and_then(|state| state.open_until)
            .is_some_and(|until| now < until)
    }

    pub fn record_success(&mut self, key: &str) {
        self.circuits.remove(key);
    }

    pub fn record_failure(&mut self, key: &str, kind: ErrorKind, now: Instant) {
        let state = self.circuits.entry(key.to_string()).or_default();
        state.failures = state.failures.saturating_add(1);
        match kind {
            ErrorKind::PermanentModel => state.open_until = Some(now + PERMANENT_COOLDOWN),
            ErrorKind::Transient if state.failures >= TRANSIENT_FAILURE_THRESHOLD => {
                state.open_until = Some(now + TRANSIENT_COOLDOWN);
            }
            _ => {}
        }
    }

    pub fn mark_tools_unsupported(&mut self, key: &str) {
        self.tools_unsupported.insert(key.to_string());
    }

    pub fn supports_tools(&self, key: &str) -> bool {
        !self.tools_unsupported.contains(key)
    }
}
