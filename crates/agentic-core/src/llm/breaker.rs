use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use super::error_kind::ErrorKind;

pub const PERMANENT_COOLDOWN: Duration = Duration::from_secs(300);
pub const TRANSIENT_COOLDOWN: Duration = Duration::from_secs(120);
pub const TRANSIENT_FAILURE_THRESHOLD: u32 = 3;
const MAX_RESET_COOLDOWN_SECONDS: u64 = 14_400;
pub const MAX_RESET_COOLDOWN: Duration = Duration::from_secs(MAX_RESET_COOLDOWN_SECONDS);
pub const BILLING_COOLDOWN: Duration = Duration::from_secs(1_800);
pub const MAX_DAILY_COOLDOWN: Duration = Duration::from_secs(SECONDS_PER_DAY);
const SECONDS_PER_DAY: u64 = 86_400;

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

pub fn seconds_until_utc_midnight(epoch_seconds: u64) -> u64 {
    SECONDS_PER_DAY - epoch_seconds % SECONDS_PER_DAY
}

fn unix_now_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

fn daily_cooldown(reset_after: Option<Duration>, epoch_seconds: u64) -> Duration {
    reset_after
        .filter(|reset| !reset.is_zero() && *reset <= MAX_DAILY_COOLDOWN)
        .unwrap_or_else(|| Duration::from_secs(seconds_until_utc_midnight(epoch_seconds)))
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
            ErrorKind::DailyQuota => {
                state.open_until = Some(now + daily_cooldown(reset_after, unix_now_seconds()));
            }
            ErrorKind::Billing => state.open_until = Some(now + BILLING_COOLDOWN),
            ErrorKind::PermanentModel | ErrorKind::ModelNotFound => {
                state.open_until = Some(now + PERMANENT_COOLDOWN);
            }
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

#[cfg(test)]
mod tests {
    use super::*;

    const MIDNIGHT_PLUS_HOUR: u64 = 1_700_000_000 - 1_700_000_000 % SECONDS_PER_DAY + 3_600;

    #[test]
    fn daily_quota_cools_down_until_utc_midnight() {
        let cooldown = daily_cooldown(None, MIDNIGHT_PLUS_HOUR);
        assert_eq!(cooldown, Duration::from_secs(SECONDS_PER_DAY - 3_600));
    }

    #[test]
    fn daily_quota_prefers_a_sane_server_reset() {
        let reset = Duration::from_secs(900);
        assert_eq!(daily_cooldown(Some(reset), MIDNIGHT_PLUS_HOUR), reset);
        let bogus = Duration::from_secs(SECONDS_PER_DAY * 3);
        let cooldown = daily_cooldown(Some(bogus), MIDNIGHT_PLUS_HOUR);
        assert_eq!(cooldown, Duration::from_secs(SECONDS_PER_DAY - 3_600));
    }

    #[test]
    fn daily_quota_opens_the_circuit_and_success_is_not_required_to_close_it() {
        let mut breaker = CircuitBreaker::new();
        let now = Instant::now();
        breaker.record_failure("openrouter/free", ErrorKind::DailyQuota, now);
        assert!(breaker.is_open("openrouter/free", now + Duration::from_secs(60)));
        assert!(!breaker.is_open("other", now));
    }

    #[test]
    fn billing_and_missing_models_open_the_circuit_without_repeats() {
        let mut breaker = CircuitBreaker::new();
        let now = Instant::now();
        breaker.record_failure("a", ErrorKind::Billing, now);
        breaker.record_failure("b", ErrorKind::ModelNotFound, now);
        breaker.record_failure("c", ErrorKind::ContentPolicy, now);
        assert!(breaker.is_open("a", now));
        assert!(breaker.is_open("b", now));
        assert!(!breaker.is_open("c", now));
    }
}
