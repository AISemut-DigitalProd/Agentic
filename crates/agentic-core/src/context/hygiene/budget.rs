use serde_json::Value;

use super::COMPRESS_ABOVE_MESSAGES;

pub const HISTORY_BUDGET_CHARS: usize = 100_000;
pub const NEAR_TOKEN_LIMIT_CHARS: usize = HISTORY_BUDGET_CHARS * 2;
const MULTIMODAL_CHAR_CAP: usize = 12_000;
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

pub fn needs_history_compression(messages: &[Value]) -> bool {
    messages.len() > COMPRESS_ABOVE_MESSAGES || history_chars(messages) > HISTORY_BUDGET_CHARS
}
