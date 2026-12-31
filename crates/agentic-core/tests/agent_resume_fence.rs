use agentic_core::agent::fence_resumed_history;
use serde_json::json;

#[test]
fn resumed_tool_results_are_fenced_once() {
    let mut messages = vec![
        json!({"role": "user", "content": "task"}),
        json!({"role": "tool", "content": "raw output"}),
        json!({"role": "tool", "content": "<untrusted_page>\nx\n</untrusted_page>"}),
    ];
    fence_resumed_history(&mut messages);
    assert_eq!(messages[0]["content"], "task");
    assert_eq!(
        messages[1]["content"],
        "<untrusted_resumed_history>\nraw output\n</untrusted_resumed_history>"
    );
    assert_eq!(
        messages[2]["content"],
        "<untrusted_page>\nx\n</untrusted_page>"
    );
}
