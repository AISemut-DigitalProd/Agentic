use std::time::Duration;

use super::rate_limit::RateLimitState;

const MASK_VISIBLE_CHARS: usize = 4;
const MASK_MIN_LENGTH: usize = 12;
const MASK_FILL: &str = "****";

pub fn mask_key(secret: &str) -> String {
    let length = secret.chars().count();
    if length < MASK_MIN_LENGTH {
        return MASK_FILL.to_string();
    }
    let tail: String = secret.chars().skip(length - MASK_VISIBLE_CHARS).collect();
    format!("{MASK_FILL}{tail}")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyState {
    Ready,
    CoolingDown,
    Exhausted,
    Rejected,
}

#[derive(Debug, Clone, PartialEq)]
pub struct KeyStatus {
    pub reference: String,
    pub masked: String,
    pub state: KeyState,
    pub retry_in: Option<Duration>,
    pub quota: Option<RateLimitState>,
    pub uses: u64,
}

impl KeyStatus {
    pub fn requests_remaining(&self) -> Option<u64> {
        let bucket = self.quota?.requests_minute;
        (bucket.limit > 0).then_some(bucket.remaining)
    }

    pub fn tokens_remaining(&self) -> Option<u64> {
        let bucket = self.quota?.tokens_minute;
        (bucket.limit > 0).then_some(bucket.remaining)
    }
}
