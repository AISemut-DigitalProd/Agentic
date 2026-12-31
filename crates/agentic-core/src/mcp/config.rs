use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use super::endpoint::{sanitize_name, transport_url};
use super::install::InstallRequest;
use super::server::{MCP_SOURCE, McpServer, parse_servers, parse_servers_from};
use crate::sandbox::Origin;
use crate::settings::write_private;

const SERVERS_KEY: &str = "servers";
const MISSING_TRANSPORT: &str = "Must include 'command' (stdio) or 'url' (HTTP)";
const NO_SERVERS: &str = "mcp.json has no servers";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpConfig {
    path: PathBuf,
    project_file: Option<PathBuf>,
}

impl McpConfig {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            project_file: None,
        }
    }

    pub fn with_project_file(mut self, project_file: Option<PathBuf>) -> Self {
        self.project_file = project_file;
        self
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn servers(&self) -> Vec<McpServer> {
        let mut servers = parse_servers(&self.read());
        let project = self.project_servers();
        let fresh: Vec<McpServer> = project
            .into_iter()
            .filter(|candidate| servers.iter().all(|known| known.name != candidate.name))
            .collect();
        servers.extend(fresh);
        servers
    }

    fn project_servers(&self) -> Vec<McpServer> {
        self.project_file
            .as_deref()
            .and_then(|file| fs::read_to_string(file).ok())
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .map(|config| parse_servers_from(&config, Origin::Project))
            .unwrap_or_default()
    }

    pub fn enabled(&self) -> Vec<McpServer> {
        self.servers().into_iter().filter(|s| s.enabled).collect()
    }

    pub fn find_enabled(&self, name: &str) -> Result<McpServer, String> {
        self.enabled()
            .into_iter()
            .find(|server| server.name == name)
            .ok_or_else(|| format!("MCP server '{name}' not found or disabled"))
    }

    pub fn install(&self, request: &InstallRequest) -> Result<String, String> {
        let safe = sanitize_name(&request.name)?;
        if request.command.is_none() && request.url.is_none() {
            return Err(MISSING_TRANSPORT.into());
        }
        if let Some(url) = &request.url {
            transport_url(url)?;
        }
        let mut config = self.read();
        servers_mut(&mut config).insert(safe.clone(), Value::Object(request.entry()));
        self.write(&config)?;
        Ok(safe)
    }

    pub fn remove(&self, name: &str) -> Result<(), String> {
        let mut config = self.read();
        let map = config[SERVERS_KEY]
            .as_object_mut()
            .ok_or_else(|| NO_SERVERS.to_string())?;
        let removed = map.remove(name).is_some()
            || sanitize_name(name).is_ok_and(|safe| map.remove(&safe).is_some());
        if !removed {
            return Err(format!("MCP server '{name}' not found"));
        }
        self.write(&config)
    }

    pub fn set_enabled(&self, name: &str, enabled: bool) -> Result<(), String> {
        let mut config = self.read();
        let entry = config[SERVERS_KEY]
            .get_mut(name)
            .and_then(Value::as_object_mut)
            .ok_or_else(|| format!("MCP server '{name}' not found"))?;
        entry.insert("enabled".into(), Value::Bool(enabled));
        self.write(&config)
    }

    pub fn list_json(&self, has_token: impl Fn(&str) -> bool) -> Vec<Value> {
        self.servers()
            .into_iter()
            .map(|server| {
                let (transport, target) = server.transport();
                json!({
                    "name": server.name,
                    "enabled": server.enabled,
                    "connected": server.enabled,
                    "transport": transport,
                    "target": target,
                    "source": MCP_SOURCE,
                    "hasToken": has_token(&server.name),
                })
            })
            .collect()
    }

    fn read(&self) -> Value {
        fs::read_to_string(&self.path)
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .filter(Value::is_object)
            .unwrap_or_else(|| json!({ SERVERS_KEY: {} }))
    }

    fn write(&self, config: &Value) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        let text = serde_json::to_string_pretty(config).map_err(|error| error.to_string())?;
        write_private(&self.path, &text).map_err(|error| error.to_string())
    }
}

fn servers_mut(config: &mut Value) -> &mut Map<String, Value> {
    if !config[SERVERS_KEY].is_object() {
        config[SERVERS_KEY] = json!({});
    }
    config[SERVERS_KEY]
        .as_object_mut()
        .expect("servers is an object")
}
