#[path = "support/tool_loop_calls.rs"]
mod tool_loop_calls;

use agentic_core::guard::{
    EXACT_FAILURE_BLOCK_AFTER, LoopSignal, NO_PROGRESS_BLOCK_AFTER, NO_PROGRESS_WARN_AFTER,
    ToolCallSignature, ToolLoopGuard, ToolLoopVerdict,
};
use serde_json::json;
use tool_loop_calls::{HARD_STOP, SAME_RESULT, SOFT, click, fail_times, signal_of, success};

#[test]
fn no_progress_warns_on_second_repeat_and_blocks_after_fifth() {
    let mut guard = ToolLoopGuard::default();
    let signature = click("e5");
    assert_eq!(
        signal_of(&guard.after_call(&signature, success(SAME_RESULT), HARD_STOP)),
        None
    );
    let second = guard.after_call(&signature, success(SAME_RESULT), HARD_STOP);
    assert_eq!(
        signal_of(&second),
        Some((LoopSignal::NoProgressWarning, NO_PROGRESS_WARN_AFTER))
    );
    for _ in NO_PROGRESS_WARN_AFTER..NO_PROGRESS_BLOCK_AFTER - 1 {
        guard.after_call(&signature, success(SAME_RESULT), HARD_STOP);
    }
    assert!(matches!(
        guard.before_call(&signature, HARD_STOP),
        ToolLoopVerdict::Allow
    ));
    guard.after_call(&signature, success(SAME_RESULT), HARD_STOP);
    assert_eq!(
        signal_of(&guard.before_call(&signature, HARD_STOP)),
        Some((LoopSignal::NoProgressBlock, NO_PROGRESS_BLOCK_AFTER))
    );
    assert!(matches!(
        guard.before_call(&signature, SOFT),
        ToolLoopVerdict::Allow
    ));
}

#[test]
fn changed_result_clears_no_progress() {
    let mut guard = ToolLoopGuard::default();
    let signature = click("e5");
    guard.after_call(&signature, success(SAME_RESULT), HARD_STOP);
    let changed = guard.after_call(&signature, success("new page"), HARD_STOP);
    assert!(matches!(changed, ToolLoopVerdict::Allow));
}

#[test]
fn reset_forgets_every_counter() {
    let mut guard = ToolLoopGuard::default();
    let signature = click("e1");
    fail_times(&mut guard, &signature, EXACT_FAILURE_BLOCK_AFTER, HARD_STOP);
    guard.reset();
    assert!(matches!(
        guard.before_call(&signature, HARD_STOP),
        ToolLoopVerdict::Allow
    ));
}

#[test]
fn signature_ignores_key_order_and_volatile_keys() {
    let plain = ToolCallSignature::from_call("type", &json!({"ref": "e1", "text": "hi"}));
    let noisy = ToolCallSignature::from_call(
        "type",
        &json!({"text": "hi", "why": "retry", "expect": "typed", "ref": "e1"}),
    );
    assert_eq!(plain, noisy);
    assert_ne!(
        plain,
        ToolCallSignature::from_call("type", &json!({"ref": "e2", "text": "hi"}))
    );
}

#[test]
fn synthetic_result_is_advice_not_an_error() {
    let mut guard = ToolLoopGuard::default();
    let signature = click("e1");
    fail_times(&mut guard, &signature, EXACT_FAILURE_BLOCK_AFTER, HARD_STOP);
    let ToolLoopVerdict::Block(notice) = guard.before_call(&signature, HARD_STOP) else {
        panic!("expected a block");
    };
    let result: serde_json::Value = serde_json::from_str(&notice.synthetic_result()).unwrap();
    assert!(
        result["tool_loop_advice"]
            .as_str()
            .unwrap()
            .contains("was not run again")
    );
    assert_eq!(result["guardrail"]["code"], "repeated_exact_failure_block");
    assert!(result.get("error").is_none());
}
