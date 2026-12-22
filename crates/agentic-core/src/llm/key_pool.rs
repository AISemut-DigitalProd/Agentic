use std::fmt;
use std::time::{Duration, Instant};

use super::key_entry::KeyEntry;
use super::key_status::{KeyState, KeyStatus, mask_key};
use super::rate_limit::{HeaderPairs, parse_rate_limit_state};

pub const RATE_LIMIT_COOLDOWN: Duration = Duration::from_secs(60);
pub const QUOTA_COOLDOWN: Duration = Duration::from_secs(3600);
const NO_KEYS_MESSAGE: &str = "No API keys are configured for this provider";
const ALL_UNAVAILABLE_MESSAGE: &str =
    "All API keys are exhausted or cooling down; add another key or wait for the quota to reset";

#[derive(Clone, PartialEq, Eq)]
pub struct KeyLease {
    pub index: usize,
    pub reference: String,
    pub secret: String,
}

impl fmt::Debug for KeyLease {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("KeyLease")
            .field("index", &self.index)
            .field("reference", &self.reference)
            .field("secret", &mask_key(&self.secret))
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyPoolError {
    NoKeys,
    AllUnavailable { retry_in: Option<Duration> },
}

impl fmt::Display for KeyPoolError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoKeys => formatter.write_str(NO_KEYS_MESSAGE),
            Self::AllUnavailable { .. } => formatter.write_str(ALL_UNAVAILABLE_MESSAGE),
        }
    }
}

pub struct KeyPool {
    entries: Vec<KeyEntry>,
    cursor: usize,
}

impl KeyPool {
    pub fn new(keys: Vec<(String, String)>) -> Self {
        let entries = keys
            .into_iter()
            .map(|(reference, secret)| KeyEntry::new(reference, secret))
            .collect();
        Self { entries, cursor: 0 }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn next_key(&mut self, now: Instant) -> Result<KeyLease, KeyPoolError> {
        if self.entries.is_empty() {
            return Err(KeyPoolError::NoKeys);
        }
        let count = self.entries.len();
        for offset in 0..count {
            let index = (self.cursor + offset) % count;
            let entry = &mut self.entries[index];
            if entry.effective_state(now) != KeyState::Ready {
                continue;
            }
            entry.uses += 1;
            self.cursor = index;
            return Ok(KeyLease {
                index,
                reference: entry.reference.clone(),
                secret: entry.secret.clone(),
            });
        }
        Err(KeyPoolError::AllUnavailable {
            retry_in: self.soonest_recovery(now),
        })
    }

    pub fn observe_headers(&mut self, index: usize, headers: &HeaderPairs) {
        if let Some(entry) = self.entries.get_mut(index) {
            entry.quota = parse_rate_limit_state(headers).or(entry.quota);
        }
    }

    pub fn record_success(&mut self, index: usize) {
        if let Some(entry) = self.entries.get_mut(index) {
            entry.state = KeyState::Ready;
            entry.blocked_until = None;
        }
    }

    pub fn record_rate_limited(&mut self, index: usize, now: Instant, reset: Option<Duration>) {
        self.block(
            index,
            KeyState::CoolingDown,
            now,
            reset,
            RATE_LIMIT_COOLDOWN,
        );
    }

    pub fn record_exhausted(&mut self, index: usize, now: Instant, reset: Option<Duration>) {
        self.block(index, KeyState::Exhausted, now, reset, QUOTA_COOLDOWN);
    }

    pub fn record_rejected(&mut self, index: usize) {
        if let Some(entry) = self.entries.get_mut(index) {
            entry.state = KeyState::Rejected;
        }
        self.advance_past(index);
    }

    pub fn status(&self, now: Instant) -> Vec<KeyStatus> {
        self.entries
            .iter()
            .map(|entry| KeyStatus {
                reference: entry.reference.clone(),
                masked: mask_key(&entry.secret),
                state: entry.effective_state(now),
                retry_in: entry.remaining_block(now),
                quota: entry.quota,
                uses: entry.uses,
            })
            .collect()
    }

    fn block(
        &mut self,
        index: usize,
        state: KeyState,
        now: Instant,
        reset: Option<Duration>,
        default_cooldown: Duration,
    ) {
        let cooldown = reset
            .filter(|duration| !duration.is_zero())
            .unwrap_or(default_cooldown);
        if let Some(entry) = self.entries.get_mut(index) {
            entry.state = state;
            entry.blocked_until = Some(now + cooldown);
        }
        self.advance_past(index);
    }

    fn advance_past(&mut self, index: usize) {
        if !self.entries.is_empty() {
            self.cursor = (index + 1) % self.entries.len();
        }
    }

    fn soonest_recovery(&self, now: Instant) -> Option<Duration> {
        self.entries
            .iter()
            .filter_map(|entry| entry.remaining_block(now))
            .min()
    }
}
