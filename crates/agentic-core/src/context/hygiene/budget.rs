use serde_json::Value;

use super::COMPRESS_ABOVE_MESSAGES;

pub const HISTORY_BUDGET_CHARS: usize = 100_000;
pub const NEAR_TOKEN_LIMIT_CHARS: usize = HISTORY_BUDGET_CHARS * 2;
const MULTIMODAL_CHAR_CAP: usize = 12_000;
pub const CHARS_PER_TOKEN: usize = 4;
pub const COMPACT_WINDOW_PERCENT: usize = 60;
const PERCENT_BASE: usize = 100;
const SYSTEM_ROLE: &str = "system";

pub fn estimate_messages_chars(messages: &[Value]) -> usize {
    messages
        .iter()
        .map(|message| match message["content"].as_str() {
            Some(text) => text.len(),
            None => message["content"]
                .to_string()
                .len()
                .min(MULTIMODAL_CHAR_CAP),
        })
        .sum()
}

pub fn near_token_limit(messages: &[Value]) -> bool {
    history_chars(messages) > NEAR_TOKEN_LIMIT_CHARS
}

pub fn history_chars(messages: &[Value]) -> usize {
    let start = usize::from(messages.first().is_some_and(|m| m["role"] == SYSTEM_ROLE));
    estimate_messages_chars(&messages[start..])
}

pub fn estimate_history_tokens(messages: &[Value]) -> usize {
    history_chars(messages) / CHARS_PER_TOKEN
}

pub fn exceeds_context_share(messages: &[Value], context_tokens: u32) -> bool {
    context_tokens > 0
        && estimate_history_tokens(messages) * PERCENT_BASE
            > context_tokens as usize * COMPACT_WINDOW_PERCENT
}

pub fn needs_history_compression(messages: &[Value], context_tokens: u32) -> bool {
    messages.len() > COMPRESS_ABOVE_MESSAGES
        || history_chars(messages) > HISTORY_BUDGET_CHARS
        || exceeds_context_share(messages, context_tokens)
}
