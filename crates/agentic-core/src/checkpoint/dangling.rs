use std::collections::HashSet;

use serde_json::{Value, json};

pub const APPROVAL_EXPIRED: &str = "An approval from the previous run expired. Request fresh approval before executing the action.";
pub const INTERRUPTED_CALL: &str =
    "The run was interrupted before this call finished. Re-check the page before repeating it.";

pub fn close_dangling_tool_calls(messages: &mut Vec<Value>, approval_expired: bool) {
    let answered: HashSet<String> = messages
        .iter()
        .filter(|message| message["role"] == "tool")
        .filter_map(|message| message["tool_call_id"].as_str().map(str::to_string))
        .collect();
    let dangling: Vec<String> = messages
        .iter()
        .filter_map(|message| message["tool_calls"].as_array())
        .flatten()
        .filter_map(|call| call["id"].as_str().map(str::to_string))
        .filter(|id| !answered.contains(id))
        .collect();
    let last = dangling.len().saturating_sub(1);
    for (index, id) in dangling.into_iter().enumerate() {
        let content = if approval_expired && index == last {
            APPROVAL_EXPIRED
        } else {
            INTERRUPTED_CALL
        };
        messages.push(json!({"role": "tool", "tool_call_id": id, "content": content}));
    }
}
