use std::collections::HashMap;

use serde_json::Value;

pub const IDENTICAL_RESULT_MIN_CHARS: usize = 512;
const TOOL_ROLE: &str = "tool";

pub fn dedupe_identical_results(messages: &mut [Value]) -> usize {
    let mut first_seen: HashMap<String, usize> = HashMap::new();
    let mut repeats: Vec<(usize, usize)> = Vec::new();
    for (index, message) in messages.iter().enumerate() {
        let Some(text) = long_tool_text(message) else {
            continue;
        };
        match first_seen.get(text) {
            Some(&original) => repeats.push((index, original)),
            None => {
                first_seen.insert(text.to_string(), index);
            }
        }
    }
    for &(index, original) in &repeats {
        let reference = reference_label(&messages[original], original);
        messages[index]["content"] = Value::String(stub(&reference));
    }
    repeats.len()
}

fn long_tool_text(message: &Value) -> Option<&str> {
    if message["role"] != TOOL_ROLE {
        return None;
    }
    message["content"]
        .as_str()
        .filter(|text| text.len() >= IDENTICAL_RESULT_MIN_CHARS)
}

fn reference_label(original: &Value, index: usize) -> String {
    match original["tool_call_id"].as_str() {
        Some(id) => format!("the earlier result of tool call {id}"),
        None => format!("the earlier tool result at message {index}"),
    }
}

fn stub(reference: &str) -> String {
    format!("[Identical result, not repeated] Same output as {reference}; reuse it.")
}
