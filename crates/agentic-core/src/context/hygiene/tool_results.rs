use serde_json::Value;

use super::dedupe_results::dedupe_identical_results;
use crate::agent::ObservationStore;

pub const TOOL_RESULT_KEEP_CHARS: usize = 400;
pub const TOOL_COMPACT_BLOCK: usize = 4;
const GIST_CHARS: usize = 120;
const TOOL_ROLE: &str = "tool";

pub fn compact_tool_results(
    messages: &mut [Value],
    store: &mut ObservationStore,
    keep_tail: usize,
) -> usize {
    let boundary = messages.len().saturating_sub(keep_tail);
    let deduped = dedupe_identical_results(&mut messages[..boundary]);
    let bulky: Vec<usize> = (0..boundary)
        .filter(|&index| is_bulky_tool_result(&messages[index]))
        .collect();
    if bulky.len() < TOOL_COMPACT_BLOCK {
        return deduped;
    }
    for &index in &bulky {
        let text = messages[index]["content"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        let id = store.insert(text.clone());
        messages[index]["content"] = Value::String(stub(&id, &text));
    }
    bulky.len() + deduped
}

fn is_bulky_tool_result(message: &Value) -> bool {
    message["role"] == TOOL_ROLE
        && message["content"]
            .as_str()
            .is_some_and(|text| text.len() > TOOL_RESULT_KEEP_CHARS)
}

fn stub(id: &str, text: &str) -> String {
    let gist: String = text
        .lines()
        .find(|line| !line.trim().is_empty())
        .unwrap_or_default()
        .chars()
        .take(GIST_CHARS)
        .collect();
    format!("[{id}] {gist} … Full result: recall_observation(id=\"{id}\").")
}
