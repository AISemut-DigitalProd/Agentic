use serde_json::{Value, json};

use crate::safety::{PAGE_LABEL, append_injection_warning, fence_untrusted_content};

const FINGERPRINT_FIELD: &str = "fp";

pub fn page_context_message(raw: &str) -> (Value, Vec<&'static str>) {
    let mut content = fence_untrusted_content(PAGE_LABEL, &format!("Page context: {raw}"));
    let signals = append_injection_warning(&mut content, raw);
    (json!({"role": "user", "content": content}), signals)
}

pub fn page_fingerprint(raw: &str) -> Option<String> {
    let snapshot: Value = serde_json::from_str(raw).ok()?;
    snapshot[FINGERPRINT_FIELD].as_str().map(str::to_string)
}
