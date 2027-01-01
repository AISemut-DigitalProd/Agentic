use serde_json::Value;

use crate::agent::extract_json;
use crate::llm::parse_message_tool_calls;

pub const TASK_PREFIX: &str = "Task: ";
const USER_ROLE: &str = "user";
const ASSISTANT_ROLE: &str = "assistant";
const DONE_ACTION: &str = "done";
const ACTION_KEY: &str = "action";
const SUMMARY_KEY: &str = "summary";
const ASSISTANT_CLIP_CHARS: usize = 1200;
const INTERNAL_USER_PREFIXES: &[&str] = &[
    "OBSERVATION:",
    "SELF-REVIEW GATE:",
    "CHECKPOINT WARNING",
    "=== AUTO-CONTINUATION HANDOFF",
];
const CLIP_SEPARATOR: &str = "\n…\n";

pub fn conversation_turns(history: &[Value]) -> Vec<Value> {
    history.iter().filter_map(conversation_turn).collect()
}

pub fn user_prompts(turns: &[Value]) -> Vec<&str> {
    turns
        .iter()
        .filter(|turn| turn["role"] == USER_ROLE)
        .filter_map(|turn| turn["content"].as_str())
        .map(|text| text.trim_start_matches(TASK_PREFIX))
        .collect()
}

pub fn is_assistant(turn: &Value) -> bool {
    turn["role"] == ASSISTANT_ROLE
}

pub fn is_user(turn: &Value) -> bool {
    turn["role"] == USER_ROLE
}

fn conversation_turn(message: &Value) -> Option<Value> {
    match message["role"].as_str()? {
        USER_ROLE => user_turn(message),
        ASSISTANT_ROLE => assistant_turn(message),
        _ => None,
    }
}

fn user_turn(message: &Value) -> Option<Value> {
    let text = message["content"].as_str()?.trim();
    let internal = INTERNAL_USER_PREFIXES
        .iter()
        .any(|prefix| text.starts_with(prefix));
    if text.is_empty() || internal {
        return None;
    }
    Some(turn(USER_ROLE, text.to_string()))
}

fn assistant_turn(message: &Value) -> Option<Value> {
    let text = assistant_text(message)?;
    Some(turn(ASSISTANT_ROLE, clip_preserving_tail(&text, ASSISTANT_CLIP_CHARS)))
}

fn clip_preserving_tail(text: &str, max_chars: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max_chars {
        return text.to_string();
    }
    let sep_len = CLIP_SEPARATOR.chars().count();
    let usable = max_chars.saturating_sub(sep_len);
    let head = usable / 2;
    let tail = usable - head;
    let mut out = String::with_capacity(text.len().min(max_chars * 4));
    out.extend(chars[..head].iter());
    out.push_str(CLIP_SEPARATOR);
    out.extend(chars[chars.len() - tail..].iter());
    out
}

fn assistant_text(message: &Value) -> Option<String> {
    if message
        .get("tool_calls")
        .is_some_and(|calls| !calls.is_null())
    {
        return done_summary_from_calls(message);
    }
    let content = message["content"].as_str()?.trim();
    if content.is_empty() {
        return None;
    }
    if !content.starts_with('{') {
        return Some(content.to_string());
    }
    match extract_json(content) {
        Some(parsed) if parsed.get(ACTION_KEY).is_some() => done_summary(&parsed),
        _ => Some(content.to_string()),
    }
}

fn done_summary_from_calls(message: &Value) -> Option<String> {
    parse_message_tool_calls(message)
        .iter()
        .filter(|call| call.name == DONE_ACTION)
        .find_map(|call| non_empty_summary(&call.arguments))
}

fn done_summary(parsed: &Value) -> Option<String> {
    if parsed[ACTION_KEY].as_str() != Some(DONE_ACTION) {
        return None;
    }
    non_empty_summary(parsed)
}

fn non_empty_summary(value: &Value) -> Option<String> {
    let summary = value[SUMMARY_KEY].as_str()?.trim();
    (!summary.is_empty()).then(|| summary.to_string())
}

fn turn(role: &str, content: String) -> Value {
    serde_json::json!({"role": role, "content": content})
}
