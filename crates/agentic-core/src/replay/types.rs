use serde::{Deserialize, Serialize};
use serde_json::Value;

const OBSERVATION_PREVIEW_CHARS: usize = 120;
const UNKNOWN_ACTION: &str = "unknown";
const ACTION_KEYS: [&str; 2] = ["action", "name"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileSnapshot {
    pub path: String,
    pub before: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StepRecord {
    pub index: u32,
    pub at: u64,
    pub action: Value,
    pub observation: String,
    pub url: String,
    pub screenshot_jpeg_base64: Option<String>,
    pub files: Vec<FileSnapshot>,
    pub irreversible: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct StepInput {
    pub at: u64,
    pub action: Value,
    pub observation: String,
    pub url: String,
    pub screenshot_png: Option<Vec<u8>>,
    pub files: Vec<FileSnapshot>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StepSummary {
    pub index: u32,
    pub at: u64,
    pub action_name: String,
    pub url: String,
    pub observation_preview: String,
    pub has_screenshot: bool,
    pub file_count: usize,
    pub irreversible: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IrreversibleAction {
    pub step: u32,
    pub action_name: String,
    pub url: String,
    pub reason: String,
}

pub fn action_name(action: &Value) -> String {
    ACTION_KEYS
        .iter()
        .find_map(|key| action[*key].as_str())
        .unwrap_or(UNKNOWN_ACTION)
        .to_string()
}

impl StepRecord {
    pub fn summary(&self) -> StepSummary {
        StepSummary {
            index: self.index,
            at: self.at,
            action_name: action_name(&self.action),
            url: self.url.clone(),
            observation_preview: self
                .observation
                .chars()
                .take(OBSERVATION_PREVIEW_CHARS)
                .collect(),
            has_screenshot: self.screenshot_jpeg_base64.is_some(),
            file_count: self.files.len(),
            irreversible: self.irreversible.clone(),
        }
    }

    pub fn irreversible_action(&self) -> Option<IrreversibleAction> {
        self.irreversible.as_ref().map(|reason| IrreversibleAction {
            step: self.index,
            action_name: action_name(&self.action),
            url: self.url.clone(),
            reason: reason.clone(),
        })
    }
}
