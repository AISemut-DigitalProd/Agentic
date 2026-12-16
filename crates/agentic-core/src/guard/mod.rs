mod failure;
mod retry;
mod stagnation;
mod verify;

pub use failure::{FailureKind, classify_failure, summarize_failure_human};
pub use retry::{RetryBudget, RetryDecision, RetryPolicy};
pub use stagnation::{StagnationGuard, StagnationVerdict};
pub use verify::{
    EVIDENCE_GATE_LOG, MILESTONE_GATE_LOG, VERIFY_EVIDENCE_NAG, VerifyNag, verify_gate,
};
