#![allow(dead_code)]

use std::collections::BTreeMap;

use agentic_core::mcp::McpServer;
use serde_json::{Value, json};
use wiremock::{MockServer, ResponseTemplate};

pub fn http_server(name: &str, mock: &MockServer) -> McpServer {
    McpServer {
        name: name.to_string(),
        command: None,
        args: Vec::new(),
        url: Some(format!("{}/mcp", mock.uri())),
        env: BTreeMap::new(),
        headers: BTreeMap::new(),
        enabled: true,
        origin: agentic_core::sandbox::Origin::Global,
        sandbox: Default::default(),
    }
}

pub fn rpc_ok(result: Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({"jsonrpc": "2.0", "id": 1, "result": result}))
}
