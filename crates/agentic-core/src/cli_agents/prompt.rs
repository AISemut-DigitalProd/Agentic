use serde_json::Value;

const SYSTEM_ROLE: &str = "system";
const ASSISTANT_ROLE: &str = "assistant";
const USER_PREFIX: &str = "User: ";
const ASSISTANT_PREFIX: &str = "Assistant: ";
const SYSTEM_HEADER: &str = "[System instructions]";
const MAX_TURNS: usize = 8;
const MAX_SYSTEM_CHARS: usize = 1500;
const TURN_SEPARATOR: &str = "\n\n";

pub fn extract_message_text(content: &Value) -> String {
    if let Some(text) = content.as_str() {
        return text.trim().to_string();
    }
    let Some(parts) = content.as_array() else {
        return String::new();
    };
    parts
        .iter()
        .filter_map(|part| part.get("text").and_then(Value::as_str))
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn format_prompt(messages: &[Value]) -> String {
    let mut system_parts = Vec::new();
    let mut turns = Vec::new();
    for message in messages {
        let text = extract_message_text(&message["content"]);
        if text.is_empty() {
            continue;
        }
        match message["role"].as_str().unwrap_or_default() {
            SYSTEM_ROLE => system_parts.push(text),
            ASSISTANT_ROLE => turns.push(format!("{ASSISTANT_PREFIX}{text}")),
            _ => turns.push(format!("{USER_PREFIX}{text}")),
        }
    }
    let body = turn_body(&turns);
    if system_parts.is_empty() {
        return body;
    }
    let system: String = system_parts
        .join("\n")
        .trim()
        .chars()
        .take(MAX_SYSTEM_CHARS)
        .collect();
    format!("{SYSTEM_HEADER}\n{system}\n\n{body}")
}

fn turn_body(turns: &[String]) -> String {
    if turns.len() <= 1 {
        let only = turns.first().map(String::as_str).unwrap_or_default();
        return only.strip_prefix(USER_PREFIX).unwrap_or(only).to_string();
    }
    let start = turns.len().saturating_sub(MAX_TURNS);
    turns[start..].join(TURN_SEPARATOR)
}
