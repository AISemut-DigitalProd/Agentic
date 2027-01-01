use serde_json::{Value, json};

use super::model_spec::ModelSpec;

const CACHE_MARK_MODELS: [&str; 2] = ["claude", "anthropic"];
const OPENROUTER_HOST: &str = "openrouter.ai";
const GEMINI_MARKER: &str = "gemini";
const SYSTEM_ROLE: &str = "system";
const RUNTIME_NOTE_PREFIX: &str = "=== RUNTIME NOTE";
const TEXT_TYPE: &str = "text";
const EPHEMERAL: &str = "ephemeral";
const TRAILING_NOTE_COUNT: usize = 1;
const FIRST_HISTORY_INDEX: usize = 1;

pub fn wants_cache_marks(spec: &ModelSpec) -> bool {
    let model = spec.model.to_lowercase();
    if CACHE_MARK_MODELS
        .iter()
        .any(|marker| model.contains(marker))
    {
        return true;
    }
    model.contains(GEMINI_MARKER) && spec.base_url.to_lowercase().contains(OPENROUTER_HOST)
}

pub fn with_cache_marks(messages: &[Value]) -> Vec<Value> {
    let mut marked = messages.to_vec();
    if let Some(system) = marked
        .first_mut()
        .filter(|first| first["role"] == SYSTEM_ROLE)
    {
        mark_last_block(system);
    }
    let history_end = stable_history_end(&marked);
    let last_stable = (FIRST_HISTORY_INDEX..history_end)
        .rev()
        .find(|&index| is_markable(&marked[index]));
    if let Some(index) = last_stable {
        mark_last_block(&mut marked[index]);
    }
    marked
}

pub fn with_tool_cache_mark(tools: &[Value]) -> Vec<Value> {
    let mut marked = tools.to_vec();
    if let Some(last) = marked.last_mut() {
        last["cache_control"] = cache_control();
    }
    marked
}

fn stable_history_end(messages: &[Value]) -> usize {
    messages
        .iter()
        .rposition(is_runtime_note)
        .unwrap_or_else(|| messages.len().saturating_sub(TRAILING_NOTE_COUNT))
}

fn is_runtime_note(message: &Value) -> bool {
    message["content"]
        .as_str()
        .is_some_and(|text| text.starts_with(RUNTIME_NOTE_PREFIX))
}

fn is_markable(message: &Value) -> bool {
    match &message["content"] {
        Value::String(text) => !text.is_empty(),
        Value::Array(blocks) => !blocks.is_empty(),
        _ => false,
    }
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
