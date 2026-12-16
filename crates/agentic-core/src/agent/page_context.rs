use serde_json::{Value, json};

const FINGERPRINT_FIELD: &str = "fp";

pub fn page_context_message(raw: &str) -> Value {
    json!({
        "role": "user",
        "content": format!("<untrusted_page>\nPage context: {raw}\n</untrusted_page>"),
    })
}

pub fn page_fingerprint(raw: &str) -> Option<String> {
    let snapshot: Value = serde_json::from_str(raw).ok()?;
    snapshot[FINGERPRINT_FIELD].as_str().map(str::to_string)
}
