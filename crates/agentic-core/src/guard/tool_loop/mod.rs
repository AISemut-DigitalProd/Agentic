mod controller;
mod notice;
mod signature;
mod thresholds;
mod tracker;

pub use controller::{CallOutcome, ToolLoopGuard};
pub use notice::{LoopSignal, ToolLoopNotice, ToolLoopVerdict};
pub use signature::{ToolCallSignature, looks_failed};
pub use thresholds::{
    EXACT_FAILURE_BLOCK_AFTER, EXACT_FAILURE_WARN_AFTER, NO_PROGRESS_BLOCK_AFTER,
    NO_PROGRESS_WARN_AFTER, SAME_TOOL_FAILURE_HALT_AFTER, SAME_TOOL_FAILURE_WARN_AFTER,
};
