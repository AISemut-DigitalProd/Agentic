use serde::{Deserialize, Serialize};

use super::number::parse_number;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum WatchCondition {
    TextChanged,
    TextContains(String),
    NumberBelow(f64),
    NumberAbove(f64),
}

impl WatchCondition {
    pub fn is_met(&self, current: &str, previous: Option<&str>) -> bool {
        match self {
            Self::TextChanged => previous.is_some_and(|before| before != current),
            Self::TextContains(needle) => contains_ignoring_case(current, needle),
            Self::NumberBelow(limit) => parse_number(current).is_some_and(|value| value < *limit),
            Self::NumberAbove(limit) => parse_number(current).is_some_and(|value| value > *limit),
        }
    }

    pub fn describe(&self) -> String {
        match self {
            Self::TextChanged => "text changed".into(),
            Self::TextContains(needle) => format!("text contains \"{needle}\""),
            Self::NumberBelow(limit) => format!("number below {limit}"),
            Self::NumberAbove(limit) => format!("number above {limit}"),
        }
    }
}

fn contains_ignoring_case(haystack: &str, needle: &str) -> bool {
    haystack.to_lowercase().contains(&needle.to_lowercase())
}
