#![allow(dead_code)]

use serde_json::{Value, json};
use wiremock::matchers::{body_partial_json, header, method};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::http_server::rpc_ok;

pub const SESSION: &str = "sess-abc";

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
