use serde::{Deserialize, Serialize};

use super::condition::WatchCondition;
use crate::marks::MARK_SELECTOR_PREFIX;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum WatchTarget {
    Selector(String),
    Mark(u32),
}

impl WatchTarget {
    pub fn selector(&self) -> String {
        match self {
            Self::Selector(selector) => selector.clone(),
            Self::Mark(number) => format!("{MARK_SELECTOR_PREFIX}\"{number}\"]"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WatchSpec {
    pub id: String,
    pub url: String,
    pub target: WatchTarget,
    pub condition: WatchCondition,
    pub interval_secs: u64,
    #[serde(default)]
    pub last_value: Option<String>,
}
