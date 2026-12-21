#[path = "support/tool_loop_calls.rs"]
mod tool_loop_calls;

use agentic_core::guard::{
    EXACT_FAILURE_BLOCK_AFTER, EXACT_FAILURE_WARN_AFTER, LoopSignal, SAME_TOOL_FAILURE_HALT_AFTER,
    SAME_TOOL_FAILURE_WARN_AFTER, ToolCallSignature, ToolLoopGuard, ToolLoopVerdict,
};
use serde_json::json;
use tool_loop_calls::{
    HARD_STOP, SAME_RESULT, SOFT, click, fail_times, failure, signal_of, success,
};

#[test]
fn exact_failure_warns_on_second_failure() {
    let mut guard = ToolLoopGuard::default();
    let first = guard.after_call(&click("e1"), failure(), HARD_STOP);
    assert_eq!(signal_of(&first), None);
    let second = guard.after_call(&click("e1"), failure(), HARD_STOP);
    assert_eq!(
        signal_of(&second),
        Some((LoopSignal::ExactFailureWarning, EXACT_FAILURE_WARN_AFTER))
    );
}

#[test]
fn exact_failure_blocks_after_fifth_failure_only_with_hard_stop() {
    let mut guard = ToolLoopGuard::default();
    let signature = click("e1");
    fail_times(
        &mut guard,
        &signature,
        EXACT_FAILURE_BLOCK_AFTER - 1,
        HARD_STOP,
    );
    assert_eq!(signal_of(&guard.before_call(&signature, HARD_STOP)), None);
    guard.after_call(&signature, failure(), HARD_STOP);
    let verdict = guard.before_call(&signature, HARD_STOP);
    assert!(matches!(verdict, ToolLoopVerdict::Block(_)));
    assert_eq!(
        signal_of(&verdict),
        Some((LoopSignal::ExactFailureBlock, EXACT_FAILURE_BLOCK_AFTER))
    );
    assert!(matches!(
        guard.before_call(&signature, SOFT),
        ToolLoopVerdict::Allow
    ));
    assert!(matches!(
        guard.before_call(&click("e2"), HARD_STOP),
        ToolLoopVerdict::Allow
    ));
}

#[test]
fn same_tool_failure_warns_on_third_failure() {
    let mut guard = ToolLoopGuard::default();
    guard.after_call(&click("e1"), failure(), HARD_STOP);
    guard.after_call(&click("e2"), failure(), HARD_STOP);
    let third = guard.after_call(&click("e3"), failure(), HARD_STOP);
    assert_eq!(
        signal_of(&third),
        Some((
            LoopSignal::SameToolFailureWarning,
            SAME_TOOL_FAILURE_WARN_AFTER
        ))
    );
}

#[test]
fn same_tool_failure_halts_on_eighth_failure_only_with_hard_stop() {
    for hard_stop in [HARD_STOP, SOFT] {
        let mut guard = ToolLoopGuard::default();
        let mut last = ToolLoopVerdict::Allow;
        for index in 0..SAME_TOOL_FAILURE_HALT_AFTER {
            last = guard.after_call(&click(&format!("e{index}")), failure(), hard_stop);
            if index + 1 < SAME_TOOL_FAILURE_HALT_AFTER {
                assert!(!matches!(last, ToolLoopVerdict::Halt(_)));
            }
        }
        assert_eq!(matches!(last, ToolLoopVerdict::Halt(_)), hard_stop);
    }
}

#[test]
fn failure_tolerant_tools_never_halt() {
    let mut guard = ToolLoopGuard::default();
    let mut last = ToolLoopVerdict::Allow;
    for index in 0..SAME_TOOL_FAILURE_HALT_AFTER {
        let signature = ToolCallSignature::from_call("navigate", &json!({"url": index}));
        last = guard.after_call(&signature, failure(), HARD_STOP);
    }
    assert!(matches!(last, ToolLoopVerdict::Warn(_)));
}

#[test]
fn progress_from_another_tool_resets_exact_failure_block() {
    let mut guard = ToolLoopGuard::default();
    let signature = click("e1");
    fail_times(&mut guard, &signature, EXACT_FAILURE_BLOCK_AFTER, HARD_STOP);
    guard.after_call(&click("e9"), success(SAME_RESULT), HARD_STOP);
    assert!(matches!(
        guard.before_call(&signature, HARD_STOP),
        ToolLoopVerdict::Allow
    ));
    let retried = guard.after_call(&signature, failure(), HARD_STOP);
    assert!(matches!(retried, ToolLoopVerdict::Allow));
}
