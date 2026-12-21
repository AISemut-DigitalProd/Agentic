mod failure;
mod retry;
mod tool_loop;
mod verify;

pub use failure::{FailureKind, classify_failure, summarize_failure_human};
pub use retry::{RetryBudget, RetryDecision, RetryPolicy};
pub use tool_loop::{
    CallOutcome, EXACT_FAILURE_BLOCK_AFTER, EXACT_FAILURE_WARN_AFTER, LoopSignal,
    NO_PROGRESS_BLOCK_AFTER, NO_PROGRESS_WARN_AFTER, SAME_TOOL_FAILURE_HALT_AFTER,
    SAME_TOOL_FAILURE_WARN_AFTER, ToolCallSignature, ToolLoopGuard, ToolLoopNotice,
    ToolLoopVerdict,
};
pub use verify::{
    EVIDENCE_GATE_LOG, MILESTONE_GATE_LOG, VERIFY_EVIDENCE_NAG, VerifyNag, verify_gate,
};
