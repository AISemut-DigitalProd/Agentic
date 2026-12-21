use std::path::Path;

use serde_json::{Map, Value};

use super::config::McpConfig;
use super::install::InstallRequest;
use crate::settings::AppPaths;

pub const DEFAULT_SERVER_NAMES: [&str; 3] = ["canva", "sequential-thinking", "memory"];
pub const MEMORY_FILE_ENV: &str = "MEMORY_FILE_PATH";
pub const MCP_MEMORY_FILE: &str = "mcp-memory.json";
const NPX: &str = "npx";
const NPX_YES: &str = "-y";
const CANVA_PACKAGE: &str = "mcp-remote@latest";
const CANVA_URL: &str = "https://mcp.canva.com/mcp";
const SEQUENTIAL_THINKING_PACKAGE: &str = "@modelcontextprotocol/server-sequential-thinking";
const MEMORY_PACKAGE: &str = "@modelcontextprotocol/server-memory";

impl McpConfig {
    pub fn ensure_defaults(&self, memory_file: &Path) -> Result<usize, String> {
        if self.path().exists() {
            return Ok(0);
        }
        let requests = default_servers(memory_file);
        requests
            .iter()
            .try_for_each(|request| self.install(request).map(drop))?;
        Ok(requests.len())
    }
}

pub fn ensure_default_servers(paths: &AppPaths) -> Result<usize, String> {
    McpConfig::new(paths.mcp_file()).ensure_defaults(&paths.data_dir.join(MCP_MEMORY_FILE))
}

pub fn default_servers(memory_file: &Path) -> Vec<InstallRequest> {
    let [canva, thinking, memory] = DEFAULT_SERVER_NAMES;
    vec![
        npx_server(canva, &[CANVA_PACKAGE, CANVA_URL], Map::new()),
        npx_server(thinking, &[SEQUENTIAL_THINKING_PACKAGE], Map::new()),
        npx_server(memory, &[MEMORY_PACKAGE], memory_env(memory_file)),
    ]
}

fn npx_server(name: &str, packages: &[&str], env: Map<String, Value>) -> InstallRequest {
    let args = std::iter::once(NPX_YES)
        .chain(packages.iter().copied())
        .map(str::to_string)
        .collect();
    InstallRequest {
        name: name.to_string(),
        command: Some(NPX.to_string()),
        args,
        url: None,
        env,
    }
}

fn memory_env(memory_file: &Path) -> Map<String, Value> {
    let mut env = Map::new();
    let path = memory_file.to_string_lossy().into_owned();
    env.insert(MEMORY_FILE_ENV.into(), Value::String(path));
    env
}
