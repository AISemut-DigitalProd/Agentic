use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use super::error_kind::ErrorKind;

pub const PERMANENT_COOLDOWN: Duration = Duration::from_secs(300);
pub const TRANSIENT_COOLDOWN: Duration = Duration::from_secs(120);
pub const TRANSIENT_FAILURE_THRESHOLD: u32 = 3;
const MAX_RESET_COOLDOWN_SECONDS: u64 = 14_400;
pub const MAX_RESET_COOLDOWN: Duration = Duration::from_secs(MAX_RESET_COOLDOWN_SECONDS);

#[derive(Debug, Clone, Default)]
struct CircuitState {
    failures: u32,
    open_until: Option<Instant>,
}

#[derive(Debug, Default)]
pub struct CircuitBreaker {
    circuits: HashMap<String, CircuitState>,
    tools_unsupported: HashSet<String>,
    rejected: HashSet<String>,
}

impl CircuitBreaker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_open(&self, key: &str, now: Instant) -> bool {
        self.rejected.contains(key)
            || self
                .circuits
                .get(key)
                .and_then(|state| state.open_until)
                .is_some_and(|until| now < until)
    }

    pub fn record_success(&mut self, key: &str) {
        self.circuits.remove(key);
    }

    pub fn record_failure(&mut self, key: &str, kind: ErrorKind, now: Instant) {
        self.record_failure_with_reset(key, kind, now, None);
    }

    pub fn record_failure_with_reset(
        &mut self,
        key: &str,
        kind: ErrorKind,
        now: Instant,
        reset_after: Option<Duration>,
    ) {
        let state = self.circuits.entry(key.to_string()).or_default();
        state.failures = state.failures.saturating_add(1);
        match kind {
            ErrorKind::Transient if reset_after.is_some_and(|reset| !reset.is_zero()) => {
                let reset = reset_after.unwrap_or_default().min(MAX_RESET_COOLDOWN);
                state.open_until = Some(now + reset);
            }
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

    pub fn mark_rejected(&mut self, key: &str) {
        self.rejected.insert(key.to_string());
    }

    pub fn is_rejected(&self, key: &str) -> bool {
        self.rejected.contains(key)
    }

    pub fn supports_tools(&self, key: &str) -> bool {
        !self.tools_unsupported.contains(key)
    }
}
