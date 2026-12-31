use std::collections::BTreeMap;

use serde_json::{Map, Value};

use crate::sandbox::{Origin, SandboxConfig};

const ROOT_KEYS: [&str; 3] = ["servers", "mcpServers", "mcp"];
pub const MCP_SOURCE: &str = "aisemut-agentic";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpServer {
    pub name: String,
    pub command: Option<String>,
    pub args: Vec<String>,
    pub url: Option<String>,
    pub env: BTreeMap<String, String>,
    pub headers: BTreeMap<String, String>,
    pub enabled: bool,
    pub origin: Origin,
    pub sandbox: SandboxConfig,
}

impl McpServer {
    pub fn is_http(&self) -> bool {
        self.url.is_some()
    }

    pub fn transport(&self) -> (&'static str, String) {
        if let Some(url) = &self.url {
            return ("http", url.clone());
        }
        match &self.command {
            Some(command) => {
                let mut parts = vec![command.clone()];
                parts.extend(self.args.iter().cloned());
                ("stdio", parts.join(" "))
            }
            None => ("unknown", String::new()),
        }
    }
}

pub fn parse_servers(config: &Value) -> Vec<McpServer> {
    parse_servers_from(config, Origin::Global)
}

pub fn parse_servers_from(config: &Value, origin: Origin) -> Vec<McpServer> {
    ROOT_KEYS
        .iter()
        .filter_map(|key| config.get(*key).and_then(Value::as_object))
        .flat_map(|map| {
            map.iter()
                .filter_map(|(name, cfg)| parse_server(name, cfg, origin))
        })
        .collect()
}

fn parse_server(name: &str, cfg: &Value, origin: Origin) -> Option<McpServer> {
    let url = cfg["url"]
        .as_str()
        .or_else(|| cfg["serverUrl"].as_str())
        .map(str::to_string);
    let command = cfg["command"].as_str().map(str::to_string);
    if command.is_none() && url.is_none() {
        return None;
    }
    let disabled = cfg["disabled"].as_bool().unwrap_or(false);
    Some(McpServer {
        name: name.to_string(),
        command,
        args: string_list(&cfg["args"]),
        url,
        env: string_map(cfg["env"].as_object()),
        headers: string_map(cfg["headers"].as_object()),
        enabled: cfg["enabled"].as_bool().unwrap_or(!disabled),
        origin,
        sandbox: SandboxConfig::parse(cfg),
    })
}

pub fn string_list(value: &Value) -> Vec<String> {
    value
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn string_map(map: Option<&Map<String, Value>>) -> BTreeMap<String, String> {
    map.map(|entries| {
        entries
            .iter()
            .filter_map(|(key, value)| Some((key.clone(), value.as_str()?.to_string())))
            .collect()
    })
    .unwrap_or_default()
}
