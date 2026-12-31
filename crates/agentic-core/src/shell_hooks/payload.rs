use serde::Serialize;
use serde_json::Value;

use super::registry::HookCall;
use crate::safety::redact_secrets;

#[derive(Serialize)]
struct ToolPayload<'a> {
    hook_event_name: &'static str,
    tool_name: &'a str,
    tool_input: Value,
    session_id: &'a str,
    cwd: String,
}

pub fn redact_value(value: &Value) -> Value {
    match value {
        Value::String(text) => Value::String(redact_secrets(text)),
        Value::Array(items) => Value::Array(items.iter().map(redact_value).collect()),
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(key, item)| (key.clone(), redact_value(item)))
                .collect(),
        ),
        other => other.clone(),
    }
}

pub fn tool_payload(call: &HookCall<'_>) -> String {
    let payload = ToolPayload {
        hook_event_name: call.event.as_str(),
        tool_name: call.tool_name,
        tool_input: redact_value(call.tool_input),
        session_id: call.session_id,
        cwd: call.cwd.display().to_string(),
    };
    serde_json::to_string(&payload).unwrap_or_default()
}
