use std::fs;
use std::path::Path;

use serde_json::{Map, Value};

use super::toml_servers::parse_toml_servers;
use crate::mcp::{InstallRequest, McpConfig, McpServer, parse_servers};

pub const SOURCE_CLAUDE: &str = "claude";
pub const SOURCE_CLAUDE_PROJECT: &str = "claude-project";
pub const SOURCE_CODEX: &str = "codex";
pub const SOURCE_CURSOR: &str = "cursor";

const CLAUDE_FILE: &str = ".claude.json";
const PROJECT_FILE: &str = ".mcp.json";
const CODEX_FILE: &str = ".codex/config.toml";
const CURSOR_FILE: &str = ".cursor/mcp.json";

#[derive(Debug, Clone, PartialEq)]
pub struct DiscoveredServer {
    pub source: &'static str,
    pub request: InstallRequest,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct McpImportReport {
    pub imported: Vec<String>,
    pub skipped: Vec<String>,
    pub failed: Vec<String>,
}

pub fn discover_mcp_servers(home: &Path, include_project: bool) -> Vec<DiscoveredServer> {
    let mut found = Vec::new();
    for (source, file) in [
        (SOURCE_CLAUDE, CLAUDE_FILE),
        (SOURCE_CLAUDE_PROJECT, PROJECT_FILE),
        (SOURCE_CURSOR, CURSOR_FILE),
    ] {
        if source == SOURCE_CLAUDE_PROJECT && !include_project {
            continue;
        }
        found.extend(json_servers(source, &home.join(file)));
    }
    found.extend(codex_servers(&home.join(CODEX_FILE)));
    found
}

pub fn import_mcp_servers(
    home: &Path,
    config: &McpConfig,
    include_project: bool,
) -> McpImportReport {
    let mut report = McpImportReport::default();
    for discovered in discover_mcp_servers(home, include_project) {
        let name = discovered.request.name.clone();
        let known = config.servers().iter().any(|server| server.name == name);
        if known || report.imported.contains(&name) {
            report.skipped.push(name);
            continue;
        }
        match config.install(&discovered.request) {
            Ok(_) => report.imported.push(name),
            Err(_) => report.failed.push(name),
        }
    }
    report
}

fn json_servers(source: &'static str, path: &Path) -> Vec<DiscoveredServer> {
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return Vec::new();
    };
    parse_servers(&value)
        .into_iter()
        .map(|server| DiscoveredServer {
            source,
            request: request_from(server),
        })
        .collect()
}

fn codex_servers(path: &Path) -> Vec<DiscoveredServer> {
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    parse_toml_servers(&text)
        .into_iter()
        .map(|server| DiscoveredServer {
            source: SOURCE_CODEX,
            request: InstallRequest {
                name: server.name,
                command: server.command,
                args: server.args,
                url: server.url,
                env: string_map(server.env),
            },
        })
        .collect()
}

fn request_from(server: McpServer) -> InstallRequest {
    InstallRequest {
        name: server.name,
        command: server.command,
        args: server.args,
        url: server.url,
        env: string_map(server.env),
    }
}

fn string_map(env: impl IntoIterator<Item = (String, String)>) -> Map<String, Value> {
    env.into_iter()
        .map(|(key, value)| (key, Value::String(value)))
        .collect()
}
