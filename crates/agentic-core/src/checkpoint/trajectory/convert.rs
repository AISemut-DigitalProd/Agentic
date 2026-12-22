use serde_json::{Value, json};

use crate::skills::scrub_for_export;

const IMAGE_PLACEHOLDER: &str = "<image>";
const TOOL_CALL_OPEN: &str = "<tool_call>";
const TOOL_CALL_CLOSE: &str = "</tool_call>";

fn speaker(role: &str) -> Option<&'static str> {
    match role {
        "system" | "developer" => Some("system"),
        "user" => Some("human"),
        "assistant" => Some("gpt"),
        "tool" => Some("tool"),
        _ => None,
    }
}

fn content_text(content: &Value) -> String {
    match content {
        Value::String(text) => text.clone(),
        Value::Array(parts) => parts
            .iter()
            .map(part_text)
            .filter(|text| !text.is_empty())
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

fn part_text(part: &Value) -> String {
    match part["type"].as_str() {
        Some("text") => part["text"].as_str().unwrap_or_default().to_string(),
        Some("image_url") => IMAGE_PLACEHOLDER.to_string(),
        _ => String::new(),
    }
}

fn tool_call_block(call: &Value) -> String {
    let function = &call["function"];
    let arguments = function["arguments"].as_str().map_or_else(
        || function["arguments"].clone(),
        |raw| serde_json::from_str(raw).unwrap_or_else(|_| json!(raw)),
    );
    let payload = json!({"name": function["name"], "arguments": arguments});
    format!("{TOOL_CALL_OPEN}{payload}{TOOL_CALL_CLOSE}")
}

fn message_text(message: &Value) -> String {
    let mut parts = vec![content_text(&message["content"])];
    if let Some(calls) = message["tool_calls"].as_array() {
        parts.extend(calls.iter().map(tool_call_block));
    }
    parts.retain(|part| !part.is_empty());
    parts.join("\n")
}

pub fn conversation_from_messages(messages: &[Value]) -> Vec<Value> {
    messages
        .iter()
        .filter_map(|message| {
            let from = speaker(message["role"].as_str()?)?;
            let text = message_text(message);
            if text.is_empty() {
                return None;
            }
            Some(json!({"from": from, "value": scrub_for_export(&text)}))
        })
        .collect()
}
