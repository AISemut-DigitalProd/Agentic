use agentic_core::agent::{AgentState, push_observation};
use serde_json::json;

fn assistant_call(id: &str, name: &str) -> serde_json::Value {
    json!({
        "role": "assistant",
        "content": "",
        "tool_calls": [{"id": id, "type": "function", "function": {"name": name, "arguments": "{}"}}]
    })
}

#[test]
fn tool_result_records_the_tool_name() {
    let mut state = AgentState {
        active_tool_call_id: Some("call_7".into()),
        ..Default::default()
    };
    state.messages.push(assistant_call("call_7", "web_search"));
    push_observation(&mut state, "results");
    let message = state.messages.last().unwrap();
    assert_eq!(message["name"], "web_search");
    assert_eq!(message["tool_call_id"], "call_7");
}

#[test]
fn tool_result_matches_the_right_call_among_several() {
    let mut state = AgentState {
        active_tool_call_id: Some("call_1".into()),
        ..Default::default()
    };
    state.messages.push(assistant_call("call_0", "read_file"));
    state.messages.push(assistant_call("call_1", "run_code"));
    push_observation(&mut state, "ok");
    assert_eq!(state.messages.last().unwrap()["name"], "run_code");
}
