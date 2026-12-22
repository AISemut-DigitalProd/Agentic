use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const MAX_TODO_CONTENT_CHARS: usize = 4000;
pub const MAX_TODO_ITEMS: usize = 256;
pub const TRUNCATION_MARKER: &str = "… [truncated]";
const MISSING_ID: &str = "?";
const MISSING_CONTENT: &str = "(no description)";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TodoStatus {
    Pending,
    InProgress,
    Completed,
    Cancelled,
}

impl TodoStatus {
    pub fn parse(text: &str) -> Self {
        match text.trim() {
            "in_progress" => Self::InProgress,
            "completed" => Self::Completed,
            "cancelled" => Self::Cancelled,
            _ => Self::Pending,
        }
    }

    pub fn is_active(self) -> bool {
        matches!(self, Self::Pending | Self::InProgress)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::InProgress => "in_progress",
            Self::Completed => "completed",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn marker(self) -> &'static str {
        match self {
            Self::Pending => "[ ]",
            Self::InProgress => "[>]",
            Self::Completed => "[x]",
            Self::Cancelled => "[~]",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TodoItem {
    pub id: String,
    pub content: String,
    pub status: TodoStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
}

impl TodoItem {
    pub fn from_value(raw: &Value) -> Self {
        Self {
            id: text_field(raw, "id").unwrap_or_else(|| MISSING_ID.to_string()),
            content: truncate(
                &text_field(raw, "content").unwrap_or_else(|| MISSING_CONTENT.to_string()),
            ),
            status: TodoStatus::parse(raw["status"].as_str().unwrap_or_default()),
            parent: text_field(raw, "parent"),
        }
    }
}

fn text_field(raw: &Value, name: &str) -> Option<String> {
    let text = match &raw[name] {
        Value::String(text) => text.trim().to_string(),
        Value::Number(number) => number.to_string(),
        _ => return None,
    };
    (!text.is_empty()).then_some(text)
}

fn truncate(content: &str) -> String {
    if content.chars().count() <= MAX_TODO_CONTENT_CHARS {
        return content.to_string();
    }
    let kept: String = content.chars().take(MAX_TODO_CONTENT_CHARS).collect();
    format!("{kept}{TRUNCATION_MARKER}")
}
