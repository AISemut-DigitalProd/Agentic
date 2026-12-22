use serde_json::Value;

use super::lookup::is_valid_registry;
use super::port::{CACHE_TTL_SECONDS, FetchOutcome, RETRY_DELAY_SECONDS};

#[derive(Debug, Default)]
pub struct RegistryState {
    pub cache: Option<Value>,
    pub etag: Option<String>,
    pub fetched_at: Option<u64>,
    pub retry_until: u64,
    pub refreshing: bool,
}

impl RegistryState {
    pub fn is_fresh(&self, now: u64) -> bool {
        self.cache.is_some()
            && self
                .fetched_at
                .is_some_and(|at| now.saturating_sub(at) < CACHE_TTL_SECONDS)
    }

    pub fn in_backoff(&self, now: u64) -> bool {
        now < self.retry_until
    }

    pub fn apply(&mut self, result: Result<FetchOutcome, String>, now: u64) -> bool {
        match result {
            Ok(FetchOutcome::Fresh { registry, etag }) if is_valid_registry(&registry) => {
                self.cache = Some(registry);
                self.etag = etag;
                self.fetched_at = Some(now);
                self.retry_until = 0;
                true
            }
            Ok(FetchOutcome::NotModified) if self.cache.is_some() => {
                self.fetched_at = Some(now);
                self.retry_until = 0;
                true
            }
            Ok(FetchOutcome::NotModified) => {
                self.etag = None;
                self.arm_backoff(now);
                false
            }
            _ => {
                self.arm_backoff(now);
                false
            }
        }
    }

    fn arm_backoff(&mut self, now: u64) {
        self.retry_until = now + RETRY_DELAY_SECONDS;
    }
}
