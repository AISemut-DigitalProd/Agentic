use reqwest::Client;
use serde_json::{Value, json};

use super::catalog::{McpTool, parse_tools};
use super::config::McpConfig;
use super::http_pool::HttpPool;
use super::oauth::{OAuthFlow, TokenStore, authorized_call, start_oauth};
use super::server::{MCP_SOURCE, McpServer};
use super::stdio_pool::StdioPool;

pub struct McpHub {
    config: McpConfig,
    tokens: TokenStore,
    stdio: StdioPool,
    http: HttpPool,
    client: Client,
}

impl McpHub {
    pub fn new(config: McpConfig, tokens: TokenStore) -> Self {
        Self {
            config,
            tokens,
            stdio: StdioPool::default(),
            http: HttpPool::default(),
            client: Client::new(),
        }
    }

    pub fn with_stdio(mut self, stdio: StdioPool) -> Self {
        self.stdio = stdio;
        self
    }

    pub fn config(&self) -> &McpConfig {
        &self.config
    }

    pub fn tokens(&self) -> &TokenStore {
        &self.tokens
    }

    pub fn list_json(&self) -> Vec<Value> {
        self.config.list_json(|name| self.tokens.has_token(name))
    }

    pub fn enabled_summary(&self) -> Vec<String> {
        self.config
            .enabled()
            .into_iter()
            .map(|server| format!("{} ({MCP_SOURCE})", server.name))
            .collect()
    }

    pub async fn request(
        &self,
        server: &str,
        method: &str,
        params: Value,
    ) -> Result<Value, String> {
        let server = self.config.find_enabled(server)?;
        self.request_on(&server, method, params).await
    }

    pub(super) async fn request_on(
        &self,
        server: &McpServer,
        method: &str,
        params: Value,
    ) -> Result<Value, String> {
        if server.is_http() {
            let (pool, client, tokens) = (&self.http, &self.client, &self.tokens);
            return authorized_call(pool, client, tokens, server, method, params).await;
        }
        self.stdio.call(server, method, params).await
    }

    pub async fn list_tools(&self, server: &str) -> Result<Vec<McpTool>, String> {
        let result = self.request(server, "tools/list", json!({})).await?;
        Ok(parse_tools(&result))
    }

    pub async fn call_tool(
        &self,
        server: &str,
        tool: &str,
        arguments: Value,
    ) -> Result<Value, String> {
        let params = json!({"name": tool, "arguments": arguments});
        self.request(server, "tools/call", params).await
    }

    pub async fn read_resource(&self, server: &str, uri: &str) -> Result<Value, String> {
        self.request(server, "resources/read", json!({"uri": uri}))
            .await
    }

    pub async fn get_prompt(
        &self,
        server: &str,
        name: &str,
        arguments: Value,
    ) -> Result<Value, String> {
        let params = json!({"name": name, "arguments": arguments});
        self.request(server, "prompts/get", params).await
    }

    pub async fn start_oauth(&self, server: &str) -> Result<OAuthFlow, String> {
        let found = self
            .config
            .servers()
            .into_iter()
            .find(|candidate| candidate.name == server)
            .ok_or_else(|| format!("MCP server '{server}' not found"))?;
        start_oauth(&self.client, &found, &self.tokens).await
    }

    pub async fn shutdown(&self) {
        self.stdio.shutdown().await;
    }
}
