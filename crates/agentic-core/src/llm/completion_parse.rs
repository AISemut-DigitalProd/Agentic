use serde_json::Value;

use super::chat_reply::ChatReply;
use super::error_kind::{ErrorKind, LlmError};
use super::reply_scrub::scrub_reply;
use super::tool_call_parse::parse_message_tool_calls;
use super::usage_counts::UsageCounts;

const ERROR_BODY_PREVIEW_CHARS: usize = 160;
const FIRST_ERROR_STATUS: u16 = 400;
const UNKNOWN_FINISH: &str = "unknown";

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
    let usage = UsageCounts::from_usage(&value["usage"]);
    let mut reply = ChatReply {
        content,
        reasoning: message["reasoning_content"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
        tool_calls,
        model: label.to_string(),
        used_native_tools: false,
        input_tokens: usage.input,
        output_tokens: usage.output,
        cached_tokens: usage.cached,
    };
    scrub_reply(&mut reply);
    if reply.tool_calls.is_empty() && reply.content.is_empty() {
        return Err(empty_completion_error(&value, body));
    }
    Ok(reply)
}

fn empty_completion_error(value: &Value, body: &str) -> LlmError {
    let choice = &value["choices"][0];
    let usage = &value["usage"];
    let message = format!(
        "response without content [finish_reason={}, reasoning_chars={}, completion_tokens={}, reasoning_tokens={}]: {}",
        choice["finish_reason"].as_str().unwrap_or(UNKNOWN_FINISH),
        choice["message"]["reasoning_content"]
            .as_str()
            .map_or(0, |text| text.chars().count()),
        usage["completion_tokens"].as_u64().unwrap_or(0),
        usage["completion_tokens_details"]["reasoning_tokens"]
            .as_u64()
            .unwrap_or(0),
        preview(body)
    );
    LlmError::new(message, ErrorKind::Transient)
}

fn preview(body: &str) -> String {
    if body.chars().count() <= ERROR_BODY_PREVIEW_CHARS {
        return body.to_string();
    }
    let head: String = body.chars().take(ERROR_BODY_PREVIEW_CHARS).collect();
    format!("{head}…")
}
