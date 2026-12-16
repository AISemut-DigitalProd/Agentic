use serde_json::Value;

use super::chat_reply::ChatReply;
use super::error_kind::{ErrorKind, LlmError};
use super::tool_call_parse::parse_message_tool_calls;

const ERROR_BODY_PREVIEW_CHARS: usize = 160;
const FIRST_ERROR_STATUS: u16 = 400;

pub fn http_error(status: u16, body: &str) -> LlmError {
    let parsed = serde_json::from_str::<Value>(body).ok();
    if let Some(message) = parsed
        .as_ref()
        .and_then(|value| value["error"]["message"].as_str())
    {
        return LlmError::classified(status, message);
    }
    LlmError::classified(status, format!("HTTP {status}: {}", preview(body)))
}

pub fn parse_completion(status: u16, body: &str, label: &str) -> Result<ChatReply, LlmError> {
    if status >= FIRST_ERROR_STATUS {
        return Err(http_error(status, body));
    }
    let value: Value = serde_json::from_str(body).map_err(|_| {
        LlmError::classified(status, format!("response is not JSON: {}", preview(body)))
    })?;
    if let Some(message) = value["error"]["message"].as_str() {
        return Err(LlmError::classified(status, message));
    }
    let message = &value["choices"][0]["message"];
    let tool_calls = parse_message_tool_calls(message);
    let content = message["content"].as_str().unwrap_or_default().to_string();
    if tool_calls.is_empty() && content.is_empty() {
        return Err(LlmError::new(
            format!("response without content: {}", preview(body)),
            ErrorKind::Transient,
        ));
    }
    let usage = &value["usage"];
    Ok(ChatReply {
        content,
        reasoning: message["reasoning_content"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
        tool_calls,
        model: label.to_string(),
        used_native_tools: false,
        input_tokens: larger_count(usage, "prompt_tokens", "input_tokens"),
        output_tokens: larger_count(usage, "completion_tokens", "output_tokens"),
        cached_tokens: usage["prompt_tokens_details"]["cached_tokens"]
            .as_u64()
            .unwrap_or(0)
            .max(usage["cache_read_input_tokens"].as_u64().unwrap_or(0)),
    })
}

fn larger_count(usage: &Value, openai_key: &str, alternate_key: &str) -> u64 {
    let primary = usage[openai_key].as_u64().unwrap_or(0);
    primary.max(usage[alternate_key].as_u64().unwrap_or(0))
}

fn preview(body: &str) -> String {
    if body.chars().count() <= ERROR_BODY_PREVIEW_CHARS {
        return body.to_string();
    }
    let head: String = body.chars().take(ERROR_BODY_PREVIEW_CHARS).collect();
    format!("{head}…")
}
