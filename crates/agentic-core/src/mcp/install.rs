use serde_json::{Map, Value};

use super::server::string_list;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct InstallRequest {
    pub name: String,
    pub command: Option<String>,
    pub args: Vec<String>,
    pub url: Option<String>,
    pub env: Map<String, Value>,
}

impl InstallRequest {
    pub fn from_action(action: &Value) -> Self {
        Self {
            name: action["name"].as_str().unwrap_or_default().to_string(),
            command: trimmed(&action["command"]),
            args: string_list(&action["args"]),
            url: trimmed(&action["url"]),
            env: action["env"].as_object().cloned().unwrap_or_default(),
        }
    }

    pub fn entry(&self) -> Map<String, Value> {
        let mut entry = Map::new();
        entry.insert("enabled".into(), Value::Bool(true));
        if let Some(command) = &self.command {
            entry.insert("command".into(), Value::String(command.clone()));
            if !self.args.is_empty() {
                let args = self.args.iter().cloned().map(Value::String).collect();
                entry.insert("args".into(), Value::Array(args));
            }
        }
        if let Some(url) = &self.url {
            entry.insert("url".into(), Value::String(url.clone()));
        }
        if !self.env.is_empty() {
            entry.insert("env".into(), Value::Object(self.env.clone()));
        }
        entry
    }
}

fn trimmed(value: &Value) -> Option<String> {
    value
        .as_str()
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_string)
}
