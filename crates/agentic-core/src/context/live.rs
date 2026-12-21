use serde_json::{Value, json};

use crate::safety::{PAGE_LABEL, fence_untrusted_content};

pub const SNAPSHOT_TEXT_CHARS: usize = 1600;

pub fn live_context_message(index: usize, payload: &str) -> Option<Value> {
    let snapshot: Value = serde_json::from_str(payload).ok()?;
    let title = snapshot["title"].as_str().unwrap_or_default();
    let url = snapshot["url"].as_str().unwrap_or_default();
    let text = snapshot["text"].as_str().unwrap_or_default();
    let live = format!("Live context [t{}] {title} <{url}>:\n{text}", index + 1);
    let content = fence_untrusted_content(PAGE_LABEL, &live);
    Some(json!({"role": "user", "content": content}))
}
