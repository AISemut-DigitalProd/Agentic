use serde_json::{Value, json};

use super::chat_reply::ToolCall;
use super::json_repair::repair_json;

pub fn default_call_id(index: usize) -> String {
    format!("call_{index}")
}

pub const INVALID_ARGUMENTS_KEY: &str = "_invalid_arguments";

pub fn parse_arguments_text(raw: &str) -> Value {
    if raw.trim().is_empty() {
        return json!({});
    }
    match serde_json::from_str(raw) {
        Ok(value) => value,
        Err(error) => repair_json(raw)
            .filter(Value::is_object)
            .unwrap_or_else(|| json!({ INVALID_ARGUMENTS_KEY: error.to_string() })),
    }
}

pub fn parse_message_tool_calls(message: &Value) -> Vec<ToolCall> {
    let Some(calls) = message["tool_calls"].as_array() else {
        return Vec::new();
    };
    calls
        .iter()
        .enumerate()
        .filter_map(|(index, call)| parse_one(index, call))
        .collect()
}

fn parse_one(index: usize, call: &Value) -> Option<ToolCall> {
    let function = call.get("function")?;
    let name = function["name"].as_str()?.trim().to_string();
    if name.is_empty() {
        return None;
    }
    let id = call["id"]
        .as_str()
        .map(str::to_string)
        .unwrap_or_else(|| default_call_id(index));
    let arguments = match &function["arguments"] {
        Value::String(raw) => parse_arguments_text(raw),
        object @ Value::Object(_) => object.clone(),
        _ => json!({}),
    };
    Some(ToolCall {
        id,
        name,
        arguments,
    })
}
