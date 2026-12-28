use futures_util::StreamExt;
use futures_util::future::join_all;
use futures_util::stream::FuturesUnordered;
use serde::Serialize;
use serde_json::{Value, json};

use super::hub::McpHub;
use super::server::McpServer;

const TOOLS_LIST: &str = "tools/list";
const RESOURCES_LIST: &str = "resources/list";
const PROMPTS_LIST: &str = "prompts/list";
const TOOLS_KEY: &str = "tools";
const RESOURCES_KEY: &str = "resources";
const PROMPTS_KEY: &str = "prompts";
const NAME_KEY: &str = "name";
const URI_KEY: &str = "uri";
const NO_SERVERS: &str = "No MCP servers enabled";

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct McpStatus {
    pub name: String,
    pub ok: bool,
    pub detail: String,
    pub tools: Vec<String>,
    pub resources: Vec<String>,
    pub prompts: Vec<String>,
}

impl McpStatus {
    pub fn failed(name: &str, error: String) -> Self {
        Self {
            name: name.to_string(),
            ok: false,
            detail: error,
            tools: Vec::new(),
            resources: Vec::new(),
            prompts: Vec::new(),
        }
    }

    pub fn line(&self) -> String {
        let mark = if self.ok { "ok" } else { "error" };
        format!("{} [{mark}] {}", self.name, self.detail)
    }
}

impl McpHub {
    pub async fn check(&self, server: &McpServer) -> McpStatus {
        let tools = match self.request_on(server, TOOLS_LIST, json!({})).await {
            Ok(result) => names(&result, TOOLS_KEY, NAME_KEY),
            Err(error) => return McpStatus::failed(&server.name, error),
        };
        let resources = self.optional_names(server, RESOURCES_LIST, RESOURCES_KEY, URI_KEY);
        let prompts = self.optional_names(server, PROMPTS_LIST, PROMPTS_KEY, NAME_KEY);
        let (resources, prompts) = futures_util::join!(resources, prompts);
        McpStatus {
            name: server.name.clone(),
            ok: true,
            detail: counts(tools.len(), resources.len(), prompts.len()),
            tools,
            resources,
            prompts,
        }
    }

    pub async fn check_all(&self) -> Vec<McpStatus> {
        let servers = self.config().enabled();
        join_all(servers.iter().map(|server| self.check(server))).await
    }

    pub async fn check_each(&self, servers: &[McpServer], mut on_status: impl FnMut(McpStatus)) {
        let mut pending: FuturesUnordered<_> =
            servers.iter().map(|server| self.check(server)).collect();
        while let Some(status) = pending.next().await {
            on_status(status);
        }
    }

    pub async fn check_named(&self, name: &str) -> McpStatus {
        match self.config().find_enabled(name) {
            Ok(server) => self.check(&server).await,
            Err(error) => McpStatus::failed(name, error),
        }
    }

    async fn optional_names(
        &self,
        server: &McpServer,
        method: &str,
        key: &str,
        field: &str,
    ) -> Vec<String> {
        self.request_on(server, method, json!({}))
            .await
            .map(|result| names(&result, key, field))
            .unwrap_or_default()
    }
}

pub fn status_summary(statuses: &[McpStatus]) -> String {
    if statuses.is_empty() {
        return NO_SERVERS.to_string();
    }
    statuses
        .iter()
        .map(McpStatus::line)
        .collect::<Vec<_>>()
        .join("\n")
}

fn names(result: &Value, key: &str, field: &str) -> Vec<String> {
    result[key]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item[field].as_str().map(str::to_string))
        .collect()
}

fn counts(tools: usize, resources: usize, prompts: usize) -> String {
    format!("{tools} tool · {resources} resource · {prompts} prompt")
}
