use std::time::{Duration, Instant};

use super::key_status::KeyState;
use super::rate_limit::RateLimitState;

pub(super) struct KeyEntry {
    pub(super) reference: String,
    pub(super) secret: String,
    pub(super) state: KeyState,
    pub(super) blocked_until: Option<Instant>,
    pub(super) quota: Option<RateLimitState>,
    pub(super) uses: u64,
}

impl KeyEntry {
    pub(super) fn new(reference: String, secret: String) -> Self {
        Self {
            reference,
            secret,
            state: KeyState::Ready,
            blocked_until: None,
            quota: None,
            uses: 0,
        }
    }

    pub(super) fn effective_state(&self, now: Instant) -> KeyState {
        match (self.state, self.blocked_until) {
            (KeyState::Rejected, _) => KeyState::Rejected,
            (state, Some(until)) if now < until => state,
            _ => KeyState::Ready,
        }
    }

    pub(super) fn remaining_block(&self, now: Instant) -> Option<Duration> {
        if self.state == KeyState::Rejected {
            return None;
        }
        self.blocked_until
            .and_then(|until| until.checked_duration_since(now))
            .filter(|left| !left.is_zero())
    }
}
