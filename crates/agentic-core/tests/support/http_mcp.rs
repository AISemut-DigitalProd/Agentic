use std::collections::BTreeMap;

use agentic_core::mcp::McpServer;
use serde_json::{Value, json};
use wiremock::matchers::{body_partial_json, header, method};
use wiremock::{Mock, MockServer, ResponseTemplate};

pub const SESSION: &str = "sess-abc";

pub fn http_server(name: &str, mock: &MockServer) -> McpServer {
    McpServer {
        name: name.to_string(),
        command: None,
        args: Vec::new(),
        url: Some(format!("{}/mcp", mock.uri())),
        env: BTreeMap::new(),
        headers: BTreeMap::new(),
        enabled: true,
    }
}

pub fn rpc_ok(result: Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({"jsonrpc": "2.0", "id": 1, "result": result}))
}

pub async fn mount_initialize(mock: &MockServer, session: &str) {
    Mock::given(method("POST"))
        .and(body_partial_json(json!({"method": "initialize"})))
        .respond_with(
            rpc_ok(json!({"protocolVersion": "2024-11-05"}))
                .insert_header("Mcp-Session-Id", session),
        )
        .mount(mock)
        .await;
    Mock::given(method("POST"))
        .and(body_partial_json(
            json!({"method": "notifications/initialized"}),
        ))
        .respond_with(ResponseTemplate::new(202))
        .mount(mock)
        .await;
}

pub async fn mount_tools_list(mock: &MockServer, session: &str) {
    Mock::given(method("POST"))
        .and(body_partial_json(json!({"method": "tools/list"})))
        .and(header("mcp-session-id", session))
        .respond_with(rpc_ok(json!({"tools": [{"name": "search"}]})))
        .mount(mock)
        .await;
}

pub async fn methods_received(mock: &MockServer) -> Vec<(String, Option<String>)> {
    mock.received_requests()
        .await
        .unwrap()
        .iter()
        .map(|request| {
            let body: Value = serde_json::from_slice(&request.body).unwrap();
            let session = request
                .headers
                .get("mcp-session-id")
                .map(|value| value.to_str().unwrap().to_string());
            (
                body["method"].as_str().unwrap_or_default().to_string(),
                session,
            )
        })
        .collect()
}
