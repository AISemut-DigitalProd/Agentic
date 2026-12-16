use std::collections::BTreeMap;

use serde_json::Value;

use super::chat_reply::{ChatReply, ToolCall};
use super::chunk::Chunk;
use super::error_kind::{ErrorKind, LlmError};
use super::tool_call_parse::{default_call_id, parse_arguments_text};

const DATA_PREFIX: &str = "data:";
const DONE_MARKER: &str = "[DONE]";
const EMPTY_STREAM: &str = "empty stream";
const FAILED_STREAM: &str = "stream failed";
const STREAM_ERROR_STATUS: u16 = 0;

#[derive(Debug, Default)]
struct PartialToolCall {
    id: String,
    name: String,
    arguments: String,
}

#[derive(Debug, Default)]
pub struct SseAccumulator {
    reply: ChatReply,
    partial_calls: BTreeMap<usize, PartialToolCall>,
}

impl SseAccumulator {
    pub fn new(model_label: String) -> Self {
        Self {
            reply: ChatReply {
                model: model_label,
                ..Default::default()
            },
            partial_calls: BTreeMap::new(),
        }
    }

    pub fn feed_line(&mut self, line: &str) -> Result<Vec<Chunk>, LlmError> {
        let Some(data) = line.trim().strip_prefix(DATA_PREFIX).map(str::trim) else {
            return Ok(Vec::new());
        };
        if data.is_empty() || data == DONE_MARKER {
            return Ok(Vec::new());
        }
        let Ok(event) = serde_json::from_str::<Value>(data) else {
            return Ok(Vec::new());
        };
        if let Some(message) = event["error"]["message"].as_str() {
            return Err(LlmError::classified(STREAM_ERROR_STATUS, message));
        }
        self.record_usage(&event["usage"]);
        Ok(self.apply_delta(&event["choices"][0]["delta"]))
    }

    pub fn finish(self, transport_ok: bool) -> Result<ChatReply, LlmError> {
        let tool_calls: Vec<ToolCall> = self
            .partial_calls
            .into_values()
            .filter(|call| !call.name.trim().is_empty())
            .map(|call| ToolCall {
                id: call.id,
                name: call.name.trim().to_string(),
                arguments: parse_arguments_text(&call.arguments),
            })
            .collect();
        if self.reply.content.trim().is_empty() && tool_calls.is_empty() {
            let message = if transport_ok {
                EMPTY_STREAM
            } else {
                FAILED_STREAM
            };
            return Err(LlmError::new(message, ErrorKind::Transient));
        }
        Ok(ChatReply {
            tool_calls,
            ..self.reply
        })
    }

    fn record_usage(&mut self, usage: &Value) {
        if !usage.is_object() {
            return;
        }
        if let Some(count) = usage["prompt_tokens"].as_u64() {
            self.reply.input_tokens = count;
        }
        if let Some(count) = usage["completion_tokens"].as_u64() {
            self.reply.output_tokens = count;
        }
        if let Some(count) = usage["prompt_tokens_details"]["cached_tokens"].as_u64() {
            self.reply.cached_tokens = count;
        }
    }

    fn apply_delta(&mut self, delta: &Value) -> Vec<Chunk> {
        let mut chunks = Vec::new();
        if let Some(text) = non_empty_str(&delta["reasoning_content"]) {
            self.reply.reasoning.push_str(text);
            chunks.push(Chunk::Reasoning(text.to_string()));
        }
        if let Some(text) = non_empty_str(&delta["content"]) {
            self.reply.content.push_str(text);
            chunks.push(Chunk::Content(text.to_string()));
        }
        for call in delta["tool_calls"].as_array().into_iter().flatten() {
            chunks.extend(self.apply_tool_delta(call));
        }
        chunks
    }

    fn apply_tool_delta(&mut self, call: &Value) -> Option<Chunk> {
        let index = call["index"]
            .as_u64()
            .and_then(|i| usize::try_from(i).ok())
            .unwrap_or(0);
        let entry = self
            .partial_calls
            .entry(index)
            .or_insert_with(|| PartialToolCall {
                id: default_call_id(index),
                ..Default::default()
            });
        if let Some(id) = non_empty_str(&call["id"]) {
            entry.id = id.to_string();
        }
        if let Some(arguments) = call["function"]["arguments"].as_str() {
            entry.arguments.push_str(arguments);
        }
        let name_part = non_empty_str(&call["function"]["name"])?;
        let was_unnamed = entry.name.is_empty();
        entry.name.push_str(name_part);
        was_unnamed.then(|| Chunk::Reasoning(format!("Preparing tool {}…\n", entry.name)))
    }
}

fn non_empty_str(value: &Value) -> Option<&str> {
    value.as_str().filter(|text| !text.is_empty())
}
