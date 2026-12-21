use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use serde_json::{Map, Value};

const VOLATILE_ARG_KEYS: [&str; 2] = ["why", "expect"];
const FAILURE_PREFIXES: [&str; 2] = ["Error", "Failed"];

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ToolCallSignature {
    pub tool: String,
    pub args: String,
}

impl ToolCallSignature {
    pub fn from_call(tool: &str, args: &Value) -> Self {
        Self {
            tool: tool.to_string(),
            args: canonical_args(args),
        }
    }
}

pub fn canonical_args(args: &Value) -> String {
    let Value::Object(fields) = args else {
        return canonical_value(args).to_string();
    };
    let kept: Map<String, Value> = fields
        .iter()
        .filter(|(key, _)| !VOLATILE_ARG_KEYS.contains(&key.as_str()))
        .map(|(key, value)| (key.clone(), canonical_value(value)))
        .collect();
    canonical_value(&Value::Object(kept)).to_string()
}

fn canonical_value(value: &Value) -> Value {
    match value {
        Value::Object(fields) => {
            let mut keys: Vec<&String> = fields.keys().collect();
            keys.sort();
            let sorted: Map<String, Value> = keys
                .into_iter()
                .map(|key| (key.clone(), canonical_value(&fields[key])))
                .collect();
            Value::Object(sorted)
        }
        Value::Array(items) => Value::Array(items.iter().map(canonical_value).collect()),
        other => other.clone(),
    }
}

pub fn result_digest(result: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    result.hash(&mut hasher);
    hasher.finish()
}

pub fn looks_failed(result: &str) -> bool {
    let trimmed = result.trim_start();
    FAILURE_PREFIXES
        .iter()
        .any(|prefix| trimmed.starts_with(prefix))
}
