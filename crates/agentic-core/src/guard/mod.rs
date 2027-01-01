mod brief_answer;
mod denial;
mod done_gates;
mod empty_reply;
mod failure;
mod grounded_numbers;
mod money_amounts;
mod promise;
mod repetition;
mod retry;
mod shrunk_answer;
mod stagnation;
mod tool_loop;
mod unbacked;
mod unrecovered;
mod verify;

pub use crate::ui_text::{EVIDENCE_GATE_LOG, MILESTONE_GATE_LOG};
pub use brief_answer::brief_answer_gate;
pub use denial::{DENIAL_NAG, denial_gate, denied_action_names, honest_summary};
pub use done_gates::DoneGates;
pub use empty_reply::{
    COSTLY_EMPTY_INPUT_TOKENS, COSTLY_EMPTY_SWITCH_AFTER, EMPTY_REPLY_ACTION, EMPTY_REPLY_DETAIL,
    EMPTY_REPLY_SWITCH_AFTER, EmptyReplyGuard, EmptyVerdict, is_empty_failure, is_empty_reply,
};
pub use failure::{FailureKind, classify_failure, summarize_failure_human};
pub use grounded_numbers::{GROUNDED_NUMBERS_NAG, grounded_numbers_gate, ungrounded_amounts};
pub use promise::{PROMISE_NAG, ends_with_promise, promise_gate};
pub use repetition::{
    DOMINANCE_DIVISOR, MIN_REPEAT_COUNT, MIN_REPETITION_CHARS, REPEAT_WINDOW_CHARS, trim_repetition,
};
pub use retry::{RetryBudget, RetryDecision, RetryPolicy};
pub use shrunk_answer::{SHRUNK_ANSWER_NAG, remember_rejected_answer, shrunk_answer_gate};
pub use stagnation::{
    STAGNATION_NOTICE, STAGNATION_WARN_AFTER, StagnationGuard, is_stagnation_signal,
};
pub use tool_loop::{
    CYCLE_HALT_AFTER, CYCLE_MAX_PERIOD, CYCLE_MIN_PERIOD, CYCLE_WARN_AFTER, CallOutcome,
    EXACT_FAILURE_BLOCK_AFTER, EXACT_FAILURE_WARN_AFTER, LoopSignal, NO_PROGRESS_BLOCK_AFTER,
    NO_PROGRESS_WARN_AFTER, SAME_TOOL_FAILURE_HALT_AFTER, SAME_TOOL_FAILURE_WARN_AFTER,
    ToolCallSignature, ToolLoopGuard, ToolLoopNotice, ToolLoopVerdict, looks_failed,
};
pub use unbacked::{UNBACKED_CLAIM_NAG, claims_action, unbacked_claim_gate};
pub use unrecovered::{FAILURE_ACTION_SEPARATOR, FAILURE_NAG, failure_gate, unrecovered_failures};
pub use verify::{VERIFY_EVIDENCE_NAG, VerifyNag, verify_gate};
