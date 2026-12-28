use serde_json::{Map, Value, json};

use super::ports::PageView;
use crate::approval::ConsentRequest;
use crate::tools::{ACTION_KEY, describe_action};

const VIEW_BOUND_PREFIXES: [&str; 2] = ["browser.", "webmcp."];
const PREVIEW_STRING_CHARS: usize = 2000;
const HIDDEN_PREVIEW_KEYS: [&str; 2] = [ACTION_KEY, "why"];

#[derive(Debug, Clone, PartialEq)]
pub struct PendingApproval {
    pub action: Value,
    pub request: ConsentRequest,
    pub view: Option<PageView>,
}

impl PendingApproval {
    pub fn is_view_bound(&self) -> bool {
        is_view_bound(&self.request.tool)
    }

    pub fn detail(&self) -> String {
        format!("{} ({})", describe_action(&self.action), self.request.host)
    }

    pub fn summary(&self) -> Value {
        json!({
            "tool": self.action[ACTION_KEY].as_str().unwrap_or(&self.request.tool),
            "risk": self.request.risk.label(),
            "host": self.request.host,
            "reason": self.action["why"].as_str(),
        })
    }

    pub fn arguments_preview(&self) -> Value {
        let Some(fields) = self.action.as_object() else {
            return Value::Null;
        };
        let shown: Map<String, Value> = fields
            .iter()
            .filter(|(key, _)| !HIDDEN_PREVIEW_KEYS.contains(&key.as_str()))
            .map(|(key, value)| (key.clone(), clip_strings(value)))
            .collect();
        if shown.is_empty() {
            return Value::Null;
        }
        Value::Object(shown)
    }
}

fn clip_strings(value: &Value) -> Value {
    match value {
        Value::String(text) => Value::String(clip_text(text)),
        Value::Array(items) => Value::Array(items.iter().map(clip_strings).collect()),
        Value::Object(fields) => Value::Object(
            fields
                .iter()
                .map(|(key, inner)| (key.clone(), clip_strings(inner)))
                .collect(),
        ),
        other => other.clone(),
    }
}

fn clip_text(text: &str) -> String {
    let mut chars = text.chars();
    let shown: String = chars.by_ref().take(PREVIEW_STRING_CHARS).collect();
    if chars.next().is_none() {
        return shown;
    }
    format!(
        "{shown}… [+{} chars]",
        text.chars().count() - PREVIEW_STRING_CHARS
    )
}

pub fn is_view_bound(tool: &str) -> bool {
    VIEW_BOUND_PREFIXES
        .iter()
        .any(|prefix| tool.starts_with(prefix))
}
