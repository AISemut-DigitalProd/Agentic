mod controller;
mod cycle;
mod notice;
mod signature;
mod thresholds;
mod tracker;

pub use controller::{CallOutcome, ToolLoopGuard};
pub use cycle::{CYCLE_HALT_AFTER, CYCLE_MAX_PERIOD, CYCLE_MIN_PERIOD, CYCLE_WARN_AFTER};
pub use notice::{LoopSignal, ToolLoopNotice, ToolLoopVerdict};
pub use signature::{ToolCallSignature, looks_failed};
pub use thresholds::{
    EXACT_FAILURE_BLOCK_AFTER, EXACT_FAILURE_WARN_AFTER, NO_PROGRESS_BLOCK_AFTER,
    NO_PROGRESS_WARN_AFTER, SAME_TOOL_FAILURE_HALT_AFTER, SAME_TOOL_FAILURE_WARN_AFTER,
};
