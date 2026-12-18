use serde_json::{Value, json};

use super::model_spec::ModelSpec;

const CACHE_MARK_MODELS: [&str; 2] = ["claude", "anthropic"];
const SYSTEM_ROLE: &str = "system";
const USER_ROLE: &str = "user";
const TEXT_TYPE: &str = "text";
const EPHEMERAL: &str = "ephemeral";
const TRAILING_NOTE_COUNT: usize = 1;
const FIRST_HISTORY_INDEX: usize = 1;

pub fn wants_cache_marks(spec: &ModelSpec) -> bool {
    let model = spec.model.to_lowercase();
    CACHE_MARK_MODELS
        .iter()
        .any(|marker| model.contains(marker))
}

pub fn with_cache_marks(messages: &[Value]) -> Vec<Value> {
    let mut marked = messages.to_vec();
    if let Some(system) = marked
        .first_mut()
        .filter(|first| first["role"] == SYSTEM_ROLE)
    {
        mark_last_block(system);
    }
    let history_end = marked.len().saturating_sub(TRAILING_NOTE_COUNT);
    let last_user = (FIRST_HISTORY_INDEX..history_end)
        .rev()
        .find(|&index| marked[index]["role"] == USER_ROLE);
    if let Some(index) = last_user {
        mark_last_block(&mut marked[index]);
    }
    marked
}

fn mark_last_block(message: &mut Value) {
    let content = message["content"].take();
    message["content"] = match content {
        Value::String(text) if !text.is_empty() => {
            json!([{"type": TEXT_TYPE, "text": text, "cache_control": cache_control()}])
        }
        Value::Array(mut blocks) => {
            if let Some(last) = blocks.last_mut() {
                last["cache_control"] = cache_control();
            }
            Value::Array(blocks)
        }
        other => other,
    };
}

fn cache_control() -> Value {
    json!({"type": EPHEMERAL})
}
