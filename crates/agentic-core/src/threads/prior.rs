use serde_json::Value;

use super::topic::topic_related;

pub const PRIOR_MESSAGE_LIMIT: usize = 20;
const USER_ROLE: &str = "user";
const ASSISTANT_ROLE: &str = "assistant";
const TASK_PREFIX: &str = "Task: ";

pub fn prior_messages(history: &[Value], task: &str) -> Vec<Value> {
    let plain: Vec<Value> = history
        .iter()
        .filter(|m| is_plain_turn(m))
        .cloned()
        .collect();
    let skip = plain.len().saturating_sub(PRIOR_MESSAGE_LIMIT);
    let mut recent: Vec<Value> = plain.into_iter().skip(skip).collect();
    while recent.first().is_some_and(|m| m["role"] == ASSISTANT_ROLE) {
        recent.remove(0);
    }
    let related = recent
        .iter()
        .filter(|m| m["role"] == USER_ROLE)
        .filter_map(|m| m["content"].as_str())
        .map(|text| text.trim_start_matches(TASK_PREFIX))
        .any(|previous| topic_related(previous, task));
    if related { recent } else { Vec::new() }
}

fn is_plain_turn(message: &Value) -> bool {
    let role = message["role"].as_str().unwrap_or_default();
    let has_calls = message
        .get("tool_calls")
        .is_some_and(|calls| !calls.is_null());
    let text = message["content"].as_str().unwrap_or_default();
    (role == USER_ROLE || role == ASSISTANT_ROLE) && !has_calls && !text.trim().is_empty()
}
