use agentic_core::approval::{Risk, page_action_risk};
use agentic_core::tools::tool_call_to_action;
use serde_json::json;

#[test]
fn direct_key_names_become_press() {
    assert_eq!(tool_call_to_action("enter", &json!({}))["key"], "Enter");
    assert_eq!(
        tool_call_to_action("arrowdown", &json!({}))["key"],
        "ArrowDown"
    );
    assert_eq!(tool_call_to_action("down", &json!({}))["key"], "ArrowDown");
    assert_eq!(tool_call_to_action("escape", &json!({}))["action"], "press");
    assert_eq!(tool_call_to_action("Tab", &json!({}))["key"], "Tab");
    assert_eq!(tool_call_to_action("a", &json!({}))["key"], "a");
    assert_eq!(tool_call_to_action("7", &json!({}))["key"], "7");
    assert_eq!(tool_call_to_action("ctrl+a", &json!({}))["keys"], "ctrl+a");
    assert_eq!(
        tool_call_to_action("ctrl+a", &json!({}))["action"],
        "shortcut"
    );
    assert_eq!(
        tool_call_to_action("unknown_tool", &json!({}))["action"],
        "unknown_tool"
    );
}

#[test]
fn key_alias_keeps_the_target_arguments() {
    let action = tool_call_to_action("enter", &json!({"selector": "#q"}));
    assert_eq!(action["action"], "press");
    assert_eq!(action["selector"], "#q");
}

#[test]
fn schema_tools_are_never_treated_as_keys() {
    assert_eq!(tool_call_to_action("done", &json!({}))["action"], "done");
    assert_eq!(
        tool_call_to_action("press", &json!({"key": "Tab"}))["key"],
        "Tab"
    );
}

#[test]
fn page_action_risk_follows_levels() {
    assert_eq!(page_action_risk("scroll", &json!({})), Risk::Read);
    assert_eq!(page_action_risk("hover", &json!({})), Risk::Read);
    assert_eq!(page_action_risk("eval_js", &json!({})), Risk::External);
    assert_eq!(page_action_risk("batch", &json!({})), Risk::External);
    assert_eq!(page_action_risk("click", &json!({})), Risk::Write);
}
