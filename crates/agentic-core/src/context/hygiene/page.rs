use serde_json::Value;

use crate::agent::ObservationStore;

const BARE_PREFIX: &str = "Page context: ";
const FENCE_OPEN: &str = "<untrusted_page>";
const FENCE_CLOSE: &str = "</untrusted_page>";
const JSON_START: char = '{';

pub fn compact_page_observations(
    messages: &mut [Value],
    store: &mut ObservationStore,
    keep_newest: usize,
) {
    let mut kept = 0usize;
    for message in messages.iter_mut().rev() {
        let Some((raw_json, url)) = message["content"].as_str().and_then(page_context) else {
            continue;
        };
        if kept < keep_newest {
            kept += 1;
            continue;
        }
        let id = store.insert(raw_json);
        message["content"] = Value::String(stub(&id, &url));
    }
}

fn page_context(text: &str) -> Option<(String, String)> {
    let raw = if let Some(bare) = text.strip_prefix(BARE_PREFIX) {
        bare.to_string()
    } else {
        let inner = text.strip_prefix(FENCE_OPEN)?;
        let inner = inner.trim_start().trim_start_matches(BARE_PREFIX);
        let json_part = inner.strip_suffix(FENCE_CLOSE).unwrap_or(inner).trim();
        if !json_part.starts_with(JSON_START) {
            return None;
        }
        json_part.to_string()
    };
    let url = serde_json::from_str::<Value>(&raw)
        .ok()
        .and_then(|value| value["url"].as_str().map(str::to_string))
        .unwrap_or_default();
    Some((raw, url))
}

fn stub(id: &str, url: &str) -> String {
    if url.is_empty() {
        format!(
            "[{id}] Page context lama diringkas. Panggil recall_observation(id=\"{id}\") jika butuh."
        )
    } else {
        format!(
            "[{id}] Page context lama ({url}) diringkas. Panggil recall_observation(id=\"{id}\") jika butuh."
        )
    }
}
