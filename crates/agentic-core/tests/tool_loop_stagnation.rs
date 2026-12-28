use agentic_core::guard::{STAGNATION_WARN_AFTER, ToolCallSignature, ToolLoopGuard};
use agentic_core::screen_diff::NO_CHANGE;
use serde_json::json;

const STAGNATION_TAG: &str = "[Stagnation:";
const SOFT: bool = false;
const READ_ONLY_STREAK: u32 = 10;

fn run_call(guard: &mut ToolLoopGuard, tool: &str, args: serde_json::Value) -> String {
    guard.observe_screen(NO_CHANGE);
    guard.begin_call(ToolCallSignature::from_call(tool, &args), String::new());
    guard.settle(format!("{tool} done"), SOFT)
}

#[test]
fn research_calls_never_count_as_screen_stagnation() {
    let mut guard = ToolLoopGuard::default();
    for index in 0..READ_ONLY_STREAK {
        let result = run_call(&mut guard, "web_search", json!({"query": index}));
        assert!(!result.contains(STAGNATION_TAG), "{result}");
    }
}

#[test]
fn page_actions_without_a_visible_change_still_warn() {
    let mut guard = ToolLoopGuard::default();
    let results: Vec<String> = (0..=STAGNATION_WARN_AFTER)
        .map(|index| run_call(&mut guard, "click", json!({"ref": index})))
        .collect();
    assert!(results.last().unwrap().contains(STAGNATION_TAG));
}

#[test]
fn research_between_page_actions_does_not_reset_the_streak() {
    let mut guard = ToolLoopGuard::default();
    let mut results = Vec::new();
    for index in 0..=STAGNATION_WARN_AFTER {
        results.push(run_call(&mut guard, "click", json!({"ref": index})));
        results.push(run_call(&mut guard, "web_extract", json!({"url": index})));
    }
    assert!(results.iter().any(|result| result.contains(STAGNATION_TAG)));
}
