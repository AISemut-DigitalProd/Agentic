use agentic_core::agent::extract_json;
use agentic_core::tools::{is_read_only, tool_call_to_action};
use serde_json::json;

#[test]
fn extract_json_from_fenced_reply() {
    let reply = "Sure:\n```json\n{\"action\":\"done\",\"summary\":\"ok\"}\n```";
    assert_eq!(extract_json(reply).unwrap()["action"], "done");
    assert!(extract_json("no json here").is_none());
}

#[test]
fn extract_json_skips_stray_braces() {
    let reply =
        "note: {unbalanced} then {\"action\":\"done\",\"summary\":\"ok {with brace}\"} trailing }";
    assert_eq!(extract_json(reply).unwrap()["summary"], "ok {with brace}");
}

#[test]
fn extract_json_handles_escaped_quotes() {
    let reply = r#"{"action":"type","text":"say \"hi\" {now}"}"#;
    assert_eq!(extract_json(reply).unwrap()["text"], "say \"hi\" {now}");
}

#[test]
fn plain_tool_becomes_action_with_args() {
    assert_eq!(
        tool_call_to_action("click", &json!({"ref":"e3"})),
        json!({"action":"click","ref":"e3"})
    );
    assert_eq!(
        tool_call_to_action("list_tabs", &json!(null)),
        json!({"action":"list_tabs"})
    );
}

#[test]
fn browser_interact_scroll_up_maps_to_negative_dy() {
    let action = tool_call_to_action(
        "browser_interact",
        &json!({"action":"scroll","value":"up","selector_or_id":"#feed"}),
    );
    assert_eq!(
        action,
        json!({"action":"scroll","dy":-700,"selector":"#feed"})
    );
}

#[test]
fn browser_interact_clear_and_type_sets_clear_flag() {
    let action = tool_call_to_action(
        "browser_interact",
        &json!({"action":"clear_and_type","value":"abc","selector":"#q"}),
    );
    assert_eq!(
        action,
        json!({"action":"type","text":"abc","clear":true,"selector":"#q"})
    );
}

#[test]
fn browser_wait_networkidle_caps_at_3000ms() {
    let action = tool_call_to_action(
        "browser_wait",
        &json!({"condition":"networkidle","timeout_ms":9000}),
    );
    assert_eq!(action["action"], "wait_for");
    assert_eq!(action["ms"], 3000);
    let selector = tool_call_to_action("browser_wait", &json!({"target":"#x"}));
    assert_eq!(selector["action"], "wait_selector");
    assert_eq!(selector["ms"], 10_000);
}

#[test]
fn browser_evaluate_js_copies_script_to_code() {
    let action = tool_call_to_action("browser_evaluate_js", &json!({"script":"1+1"}));
    assert_eq!(action["action"], "eval_js");
    assert_eq!(action["code"], "1+1");
}

#[test]
fn organize_files_moves_action_to_op() {
    let action = tool_call_to_action("organize_files", &json!({"action":"move"}));
    assert_eq!(
        (action["action"].as_str(), action["op"].as_str()),
        (Some("organize_files"), Some("move"))
    );
}

#[test]
fn schedule_and_delegate_are_not_read_only() {
    assert!(is_read_only("list_tabs"));
    assert!(is_read_only("milestone_update"));
    assert!(!is_read_only("schedule"));
    assert!(!is_read_only("delegate_task"));
    assert!(!is_read_only("click"));
}
