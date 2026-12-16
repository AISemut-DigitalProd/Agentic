mod failure;
mod retry;
mod stagnation;

pub use failure::{FailureKind, classify_failure, summarize_failure_human};
pub use retry::{RetryBudget, RetryDecision, RetryPolicy};
pub use stagnation::{StagnationGuard, StagnationVerdict};
