use std::collections::HashMap;

use super::failure::{FailureKind, classify_failure, summarize_failure_human};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryPolicy {
    pub max_per_action: u32,
    pub max_per_run: u32,
    pub base_backoff_ms: u64,
    pub max_backoff_ms: u64,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_per_action: 2,
            max_per_run: 6,
            base_backoff_ms: 400,
            max_backoff_ms: 3_200,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RetryDecision {
    Retry {
        attempt: u32,
        remaining_run: u32,
        backoff_ms: u64,
        kind: FailureKind,
        hint: String,
    },
    Stop {
        kind: FailureKind,
        human_summary: String,
    },
}

const MAX_BACKOFF_SHIFT: u32 = 16;
const SINGLE_RETRY: u32 = 1;
const MIN_BACKOFF_MS: u64 = 1;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RetryBudget {
    policy: RetryPolicy,
    total_retries: u32,
    per_action: HashMap<String, u32>,
    last_summary: Option<String>,
}

impl RetryBudget {
    pub fn new(policy: RetryPolicy) -> Self {
        Self {
            policy,
            ..Self::default()
        }
    }

    pub fn last_summary(&self) -> Option<&str> {
        self.last_summary.as_deref()
    }

    pub fn reset(&mut self) {
        *self = Self::new(self.policy);
    }

    pub fn record_attempt(&mut self, action_key: &str, detail: &str) -> RetryDecision {
        let kind = classify_failure(detail);
        if !kind.is_retryable() {
            return self.stop(kind, summarize_failure_human(kind, action_key, detail));
        }
        let used = self.per_action.get(action_key).copied().unwrap_or_default();
        if used >= self.policy.max_per_action || self.total_retries >= self.policy.max_per_run {
            let noun = if self.total_retries == SINGLE_RETRY {
                "retry"
            } else {
                "retries"
            };
            let summary = format!(
                "{} Retry budget exhausted after {} {noun} this run.",
                summarize_failure_human(kind, action_key, detail),
                self.total_retries
            );
            return self.stop(kind, summary);
        }
        let attempt = used + 1;
        self.per_action.insert(action_key.to_string(), attempt);
        self.total_retries += 1;
        self.last_summary = None;
        RetryDecision::Retry {
            attempt,
            remaining_run: self.policy.max_per_run.saturating_sub(self.total_retries),
            backoff_ms: self.backoff_ms(attempt),
            kind,
            hint: kind.recovery_hint().to_string(),
        }
    }

    fn backoff_ms(&self, attempt: u32) -> u64 {
        let shift = attempt.saturating_sub(1).min(MAX_BACKOFF_SHIFT);
        self.policy
            .base_backoff_ms
            .saturating_mul(1u64 << shift)
            .min(self.policy.max_backoff_ms)
            .max(MIN_BACKOFF_MS)
    }

    fn stop(&mut self, kind: FailureKind, human_summary: String) -> RetryDecision {
        self.last_summary = Some(human_summary.clone());
        RetryDecision::Stop {
            kind,
            human_summary,
        }
    }
}
