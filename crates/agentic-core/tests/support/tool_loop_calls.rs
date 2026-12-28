#![allow(dead_code)]

use agentic_core::guard::{
    CallOutcome, LoopSignal, ToolCallSignature, ToolLoopGuard, ToolLoopVerdict,
};
use serde_json::json;

pub const HARD_STOP: bool = true;
pub const SOFT: bool = false;
pub const SAME_RESULT: &str = "same page";

pub fn click(target: &str) -> ToolCallSignature {
    ToolCallSignature::from_call("click", &json!({"ref": target}))
}

pub fn failure() -> CallOutcome<'static> {
    CallOutcome {
        failed: true,
        progress_marker: "",
    }
}

pub fn success(marker: &str) -> CallOutcome<'_> {
    CallOutcome {
        failed: false,
        progress_marker: marker,
    }
}

pub fn signal_of(verdict: &ToolLoopVerdict) -> Option<(LoopSignal, u32)> {
    match verdict {
        ToolLoopVerdict::Allow => None,
        ToolLoopVerdict::Warn(notice)
        | ToolLoopVerdict::Block(notice)
        | ToolLoopVerdict::Halt(notice) => Some((notice.signal, notice.count)),
    }
}

pub fn fail_times(
    guard: &mut ToolLoopGuard,
    signature: &ToolCallSignature,
    times: u32,
    hard_stop: bool,
) -> ToolLoopVerdict {
    let mut last = ToolLoopVerdict::Allow;
    for _ in 0..times {
        last = guard.after_call(signature, failure(), hard_stop);
    }
    last
}
