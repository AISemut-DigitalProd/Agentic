use std::future::Future;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use super::error_kind::{ErrorKind, LlmError};
use super::key_pool::{KeyLease, KeyPool, KeyPoolError};

const QUOTA_MARKERS: [&str; 6] = [
    "insufficient_quota",
    "quota",
    "billing",
    "credit",
    "exceeded your current",
    "exhausted",
];
const RATE_LIMIT_MARKERS: [&str; 3] = ["429", "rate limit", "too many requests"];
const REJECTION_MARKERS: [&str; 4] = [
    "invalid api key",
    "incorrect api key",
    "unauthorized",
    "401",
];

pub type SharedKeyPool = Arc<Mutex<KeyPool>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyFailure {
    RateLimited(Option<Duration>),
    QuotaExhausted(Option<Duration>),
    Rejected,
    Other,
}

fn mentions(message: &str, markers: &[&str]) -> bool {
    let lowered = message.to_ascii_lowercase();
    markers.iter().any(|marker| lowered.contains(marker))
}

pub fn classify_key_failure(error: &LlmError) -> KeyFailure {
    if mentions(&error.message, &QUOTA_MARKERS) {
        return KeyFailure::QuotaExhausted(error.reset_after);
    }
    if error.kind == ErrorKind::Transient && mentions(&error.message, &RATE_LIMIT_MARKERS) {
        return KeyFailure::RateLimited(error.reset_after);
    }
    if error.kind == ErrorKind::PermanentModel && mentions(&error.message, &REJECTION_MARKERS) {
        return KeyFailure::Rejected;
    }
    KeyFailure::Other
}

pub fn lock_pool(pool: &SharedKeyPool) -> MutexGuard<'_, KeyPool> {
    pool.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn exhausted_error(error: KeyPoolError) -> LlmError {
    let reset_after = match error {
        KeyPoolError::AllUnavailable { retry_in } => retry_in,
        KeyPoolError::NoKeys => None,
    };
    LlmError::new(error.to_string(), ErrorKind::Transient).with_reset_after(reset_after)
}

fn apply_failure(pool: &SharedKeyPool, index: usize, failure: KeyFailure) {
    let now = Instant::now();
    let mut guard = lock_pool(pool);
    match failure {
        KeyFailure::RateLimited(reset) => guard.record_rate_limited(index, now, reset),
        KeyFailure::QuotaExhausted(reset) => guard.record_exhausted(index, now, reset),
        KeyFailure::Rejected => guard.record_rejected(index),
        KeyFailure::Other => {}
    }
}

pub async fn with_rotation<T, F, Fut>(pool: &SharedKeyPool, mut attempt: F) -> Result<T, LlmError>
where
    F: FnMut(KeyLease) -> Fut,
    Fut: Future<Output = Result<T, LlmError>>,
{
    loop {
        let lease = lease_key(pool)?;
        let index = lease.index;
        let result = attempt(lease).await;
        if !settle_key(pool, index, &result) {
            return result;
        }
    }
}

pub(super) fn lease_key(pool: &SharedKeyPool) -> Result<KeyLease, LlmError> {
    lock_pool(pool)
        .next_key(Instant::now())
        .map_err(exhausted_error)
}

pub(super) fn settle_key<T>(
    pool: &SharedKeyPool,
    index: usize,
    result: &Result<T, LlmError>,
) -> bool {
    let Err(error) = result else {
        lock_pool(pool).record_success(index);
        return false;
    };
    let failure = classify_key_failure(error);
    if failure == KeyFailure::Other {
        return false;
    }
    apply_failure(pool, index, failure);
    true
}
