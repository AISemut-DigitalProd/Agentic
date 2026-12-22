use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::llm::ModelSpec;

const MODEL_KEY_PREFIX: &str = "model:";
const REDACTED: &str = "[REDACTED]";

#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Secrets(BTreeMap<String, String>);

impl Secrets {
    pub fn get(&self, key: &str) -> Option<&str> {
        self.0.get(key).map(String::as_str)
    }

    pub fn set(&mut self, key: String, value: String) {
        if value.is_empty() {
            self.0.remove(&key);
            return;
        }
        self.0.insert(key, value);
    }
}

impl Secrets {
    pub fn absorb(&mut self, other: &Secrets) {
        self.0.extend(
            other
                .0
                .iter()
                .map(|(key, value)| (key.clone(), value.clone())),
        );
    }
}

impl<const N: usize> From<[(String, String); N]> for Secrets {
    fn from(entries: [(String, String); N]) -> Self {
        Self(BTreeMap::from(entries))
    }
}

impl fmt::Debug for Secrets {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_map()
            .entries(self.0.keys().map(|key| (key, REDACTED)))
            .finish()
    }
}

pub fn secret_key_for(spec: &ModelSpec) -> String {
    format!("{MODEL_KEY_PREFIX}{}", spec.display_label())
}
