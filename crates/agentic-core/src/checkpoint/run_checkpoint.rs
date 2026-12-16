use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RunCheckpoint {
    #[serde(default)]
    pub task: String,
    #[serde(default)]
    pub step: u32,
    #[serde(default)]
    pub messages: Vec<Value>,
    #[serde(default)]
    pub pending: Option<Value>,
    #[serde(default)]
    pub done: bool,
    #[serde(default)]
    pub at: u64,
}

impl RunCheckpoint {
    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string(self).map_err(|error| error.to_string())
    }

    pub fn from_json(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|error| error.to_string())
    }
}
