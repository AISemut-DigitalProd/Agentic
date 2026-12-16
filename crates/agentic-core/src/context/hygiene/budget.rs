use serde_json::Value;

pub const NEAR_TOKEN_LIMIT_CHARS: usize = 26_000;
const MULTIMODAL_CHAR_CAP: usize = 12_000;
const RECENT_UNTOUCHED: usize = 14;
const TRIM_CHARS: usize = 1200;
const IMAGE_PART_TYPE: &str = "image_url";
const IMAGE_MARKERS: [&str; 2] = ["data:image", "image_url"];
const OMITTED_IMAGE: &str = "[older image omitted to save tokens]";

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
    estimate_messages_chars(messages) > NEAR_TOKEN_LIMIT_CHARS
}

pub fn compress_messages(mut messages: Vec<Value>) -> Vec<Value> {
    let len = messages.len();
    for (index, message) in messages.iter_mut().enumerate() {
        if index + RECENT_UNTOUCHED >= len || message["role"] == "system" {
            continue;
        }
        if let Some(parts) = message["content"].as_array_mut() {
            parts.retain(|part| part["type"] != IMAGE_PART_TYPE);
            continue;
        }
        let Some(text) = message["content"].as_str() else {
            continue;
        };
        let replacement = if IMAGE_MARKERS.iter().any(|marker| text.contains(marker)) {
            OMITTED_IMAGE.to_string()
        } else if text.len() > TRIM_CHARS {
            let head: String = text.chars().take(TRIM_CHARS).collect();
            format!("{head}… [older context trimmed]")
        } else {
            continue;
        };
        message["content"] = Value::String(replacement);
    }
    messages
}
