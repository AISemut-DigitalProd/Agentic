#[path = "support/fake_mcp.rs"]
mod fake_mcp;

use agentic_core::mcp::{METHOD_NOT_FOUND, McpServer, StdioPool};
use fake_mcp::fake_server;
use serde_json::{Value, json};

fn tool_json(result: &Value) -> Value {
    let text = result["content"][0]["text"].as_str().unwrap();
    serde_json::from_str(text).unwrap()
}

async fn whoami(pool: &StdioPool, server: &McpServer) -> Value {
    let params = json!({"name": "whoami", "arguments": {}});
    tool_json(&pool.call(server, "tools/call", params).await.unwrap())
}

#[tokio::test]
async fn two_calls_share_one_process() {
    let pool = StdioPool::default();
    let server = fake_server("fake");
    let first = whoami(&pool, &server).await;
    let second = whoami(&pool, &server).await;
    assert_eq!(first["pid"], second["pid"]);
    assert_eq!(first["calls"], 1);
    assert_eq!(second["calls"], 2);
    let session = pool.session(&server).await.unwrap();
    assert_eq!(json!(session.pid()), first["pid"]);
    pool.shutdown().await;
}

#[tokio::test]
async fn dead_process_is_restarted_on_next_call() {
    let pool = StdioPool::default();
    let server = fake_server("fake");
    let before = whoami(&pool, &server).await;
    let crash = pool
        .call(&server, "tools/call", json!({"name": "crash"}))
        .await;
    assert!(crash.is_err());
    let after = whoami(&pool, &server).await;
    assert_ne!(before["pid"], after["pid"]);
    assert_eq!(after["calls"], 1);
    pool.shutdown().await;
}

#[tokio::test]
async fn changed_config_spawns_a_fresh_process() {
    let pool = StdioPool::default();
    let server = fake_server("fake");
    let before = whoami(&pool, &server).await;
    let mut changed = server.clone();
    changed.env.insert("MODE".into(), "x".into());
    let after = whoami(&pool, &changed).await;
    assert_ne!(before["pid"], after["pid"]);
    pool.shutdown().await;
}

#[tokio::test]
async fn rpc_errors_are_returned_as_messages() {
    let pool = StdioPool::default();
    let server = fake_server("fake");
    let error = pool
        .call(&server, "tools/call", json!({"name": "nope"}))
        .await
        .unwrap_err();
    assert_eq!(error, "unknown: nope");
    pool.shutdown().await;
}

#[tokio::test]
async fn unsupported_server_requests_get_method_not_found() {
    let pool = StdioPool::default();
    let server = fake_server("fake");
    let params = json!({"name": "ask_client", "arguments": {"method": "roots/list"}});
    let reply = tool_json(&pool.call(&server, "tools/call", params).await.unwrap());
    assert_eq!(reply["error"]["code"], METHOD_NOT_FOUND);
    pool.shutdown().await;
}

#[tokio::test]
async fn missing_command_fails_to_spawn() {
    let pool = StdioPool::default();
    let mut server = fake_server("ghost");
    server.command = Some("/nonexistent/mcp-binary".into());
    let error = pool
        .call(&server, "tools/list", json!({}))
        .await
        .unwrap_err();
    assert!(
        error.starts_with("spawn /nonexistent/mcp-binary"),
        "{error}"
    );
}
