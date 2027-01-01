use serde_json::Value;

use super::chat_reply::ChatReply;
use crate::usage::estimate_tokens;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UsageCounts {
    pub input: u64,
    pub output: u64,
    pub cached: u64,
}

impl UsageCounts {
    pub fn from_usage(usage: &Value) -> Self {
        Self {
            input: larger_count(usage, "prompt_tokens", "input_tokens"),
            output: larger_count(usage, "completion_tokens", "output_tokens"),
            cached: count(&usage["prompt_tokens_details"]["cached_tokens"])
                .max(count(&usage["cache_read_input_tokens"]))
                .max(count(&usage["prompt_cache_hit_tokens"])),
        }
    }

    pub fn merge_max(&mut self, other: Self) {
        self.input = self.input.max(other.input);
        self.output = self.output.max(other.output);
        self.cached = self.cached.max(other.cached);
    }
}

fn larger_count(usage: &Value, openai_key: &str, alternate_key: &str) -> u64 {
    count(&usage[openai_key]).max(count(&usage[alternate_key]))
}

fn count(value: &Value) -> u64 {
    value.as_u64().unwrap_or(0)
}

pub fn fill_missing_usage(reply: &mut ChatReply, messages: &[Value]) {
    if reply.input_tokens == 0 {
        let request_text = serde_json::to_string(messages).unwrap_or_default();
        reply.input_tokens = estimate_tokens(&request_text);
    }
    if reply.output_tokens == 0 && !reply.content.is_empty() {
        reply.output_tokens = estimate_tokens(&reply.content);
    }
}
