use serde_json::{Value, json};

use crate::context_files::SiteNotes;
use crate::safety::{PAGE_LABEL, append_injection_warning, fence_untrusted_content};

const URL_FIELD: &str = "url";
const FINGERPRINT_FIELD: &str = "fp";
const BLANK_PAGE_URLS: [&str; 2] = ["", "about:blank"];

pub fn page_context_message(raw: &str) -> (Value, Vec<&'static str>) {
    let mut content = fence_untrusted_content(PAGE_LABEL, &format!("Page context: {raw}"));
    let signals = append_injection_warning(&mut content, raw);
    (json!({"role": "user", "content": content}), signals)
}

pub fn is_blank_page(raw: &str) -> bool {
    serde_json::from_str::<Value>(raw)
        .ok()
        .and_then(|snapshot| {
            snapshot[URL_FIELD]
                .as_str()
                .map(str::trim)
                .map(is_blank_url)
        })
        .unwrap_or(false)
}

fn is_blank_url(url: &str) -> bool {
    BLANK_PAGE_URLS.contains(&url)
}

pub fn page_fingerprint(raw: &str) -> Option<String> {
    let snapshot: Value = serde_json::from_str(raw).ok()?;
    snapshot[FINGERPRINT_FIELD].as_str().map(str::to_string)
}

pub fn site_note_message(notes: &SiteNotes, raw: &str) -> Option<Value> {
    let snapshot: Value = serde_json::from_str(raw).ok()?;
    let note = notes.lookup(snapshot[URL_FIELD].as_str()?)?;
    Some(json!({"role": "user", "content": note}))
}
