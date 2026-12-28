use std::collections::BTreeMap;

use serde_json::Value;

use super::chat_reply::{ChatReply, ToolCall};
use super::chunk::Chunk;
use super::error_kind::{ErrorKind, LlmError};
use super::stream_diagnostics::StreamDiagnostics;
use super::think_scrubber::ThinkScrubber;
use super::tool_call_parse::{default_call_id, parse_arguments_text};
use super::usage_counts::UsageCounts;

const DATA_PREFIX: &str = "data:";
const DONE_MARKER: &str = "[DONE]";
const EMPTY_STREAM: &str = "empty stream (no content/tool_calls)";
const FAILED_STREAM: &str = "stream failed (transport error or connection dropped)";
const REASONING_ONLY: &str = "reasoning only (no content/tool_calls)";
const RUNAWAY_REASONING: &str = "reasoning budget exceeded (aborted to lower effort)";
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
    diagnostics: StreamDiagnostics,
    runaway: bool,
    scrubber: ThinkScrubber,
}

impl SseAccumulator {
    pub fn new(model_label: String) -> Self {
        Self {
            reply: ChatReply {
                model: model_label,
                ..Default::default()
            },
            ..Default::default()
        }
    }

    pub fn feed_line(&mut self, line: &str) -> Result<Vec<Chunk>, LlmError> {
        let Some(data) = line.trim().strip_prefix(DATA_PREFIX).map(str::trim) else {
            self.diagnostics.push_raw(line);
            return Ok(Vec::new());
        };
        if data.is_empty() || data == DONE_MARKER {
            return Ok(Vec::new());
        }
        let Ok(event) = serde_json::from_str::<Value>(data) else {
            self.diagnostics.push_raw(data);
            return Ok(Vec::new());
        };
        if let Some(message) = event["error"]["message"].as_str() {
            return Err(LlmError::classified(STREAM_ERROR_STATUS, message));
        }
        self.record_usage(&event["usage"]);
        if let Some(finish) = non_empty_str(&event["choices"][0]["finish_reason"]) {
            self.diagnostics.finish_reason = finish.to_string();
        }
        Ok(self.apply_delta(&event["choices"][0]["delta"]))
    }

    pub fn diagnostics_mut(&mut self) -> &mut StreamDiagnostics {
        &mut self.diagnostics
    }

    pub fn reasoning_without_answer(&self) -> bool {
        self.diagnostics.reasoning_chars > 0
            && self.reply.content.trim().is_empty()
            && self.partial_calls.is_empty()
    }

    pub fn exceeds_reasoning_limit(&self, limit: Option<usize>) -> bool {
        limit.is_some_and(|limit| self.diagnostics.reasoning_chars >= limit)
            && self.reasoning_without_answer()
    }

    pub fn mark_runaway(&mut self) {
        self.runaway = true;
    }

    pub fn finish(mut self, transport_ok: bool) -> Result<ChatReply, LlmError> {
        let held_tail = self.scrubber.flush();
        self.reply.content.push_str(&held_tail);
        let reason = self.failure_reason(transport_ok);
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
            let message = self.diagnostics.describe(reason);
            return Err(LlmError::new(message, ErrorKind::Transient));
        }
        Ok(ChatReply {
            tool_calls,
            ..self.reply
        })
    }

    fn failure_reason(&self, transport_ok: bool) -> &'static str {
        if self.runaway {
            return RUNAWAY_REASONING;
        }
        if !transport_ok {
            return FAILED_STREAM;
        }
        if self.diagnostics.reasoning_chars > 0 {
            return REASONING_ONLY;
        }
        EMPTY_STREAM
    }

    fn record_usage(&mut self, usage: &Value) {
        if !usage.is_object() {
            return;
        }
        let mut counts = UsageCounts {
            input: self.reply.input_tokens,
            output: self.reply.output_tokens,
            cached: self.reply.cached_tokens,
        };
        counts.merge_max(UsageCounts::from_usage(usage));
        self.reply.input_tokens = counts.input;
        self.reply.output_tokens = counts.output;
        self.reply.cached_tokens = counts.cached;
    }

    fn apply_delta(&mut self, delta: &Value) -> Vec<Chunk> {
        let mut chunks = Vec::new();
        if let Some(text) = non_empty_str(&delta["reasoning_content"]) {
            self.reply.reasoning.push_str(text);
            self.diagnostics.reasoning_chars += text.chars().count();
            chunks.push(Chunk::Reasoning(text.to_string()));
        }
        if let Some(text) = non_empty_str(&delta["content"]) {
            self.diagnostics.content_chars += text.chars().count();
            let visible = self.scrubber.feed(text);
            if !visible.is_empty() {
                self.reply.content.push_str(&visible);
                chunks.push(Chunk::Content(visible));
            }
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
