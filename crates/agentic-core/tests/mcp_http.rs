#[path = "support/http_mcp.rs"]
mod http_mcp;
#[path = "support/http_server.rs"]
mod http_server;

use agentic_core::mcp::{ENDPOINT_POLICY_ERROR, HttpPool, parse_rpc_text};
use http_mcp::{SESSION, methods_received, mount_initialize, mount_tools_list};
use http_server::{http_server, rpc_ok};
use serde_json::json;
use wiremock::matchers::{body_partial_json, header, method};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn session_id_from_initialize_is_sent_on_later_requests() {
    let mock = MockServer::start().await;
    mount_initialize(&mock, SESSION).await;
    mount_tools_list(&mock, SESSION).await;
    let pool = HttpPool::default();
    let server = http_server("remote", &mock);
    let result = pool
        .call(&server, "tools/list", json!({}), None)
        .await
        .unwrap();
    assert_eq!(result["tools"][0]["name"], "search");
    pool.call(&server, "tools/list", json!({}), None)
        .await
        .unwrap();
    let session = Some(SESSION.to_string());
    assert_eq!(
        methods_received(&mock).await,
        vec![
            ("initialize".to_string(), None),
            ("notifications/initialized".to_string(), session.clone()),
            ("tools/list".to_string(), session.clone()),
            ("tools/list".to_string(), session),
        ]
    );
    assert_eq!(
        pool.session(&server).await.session_id().await.as_deref(),
        Some(SESSION)
    );
}

#[tokio::test]
async fn expired_session_reinitializes_once() {
    let mock = MockServer::start().await;
    mount_initialize(&mock, SESSION).await;
    Mock::given(method("POST"))
        .and(body_partial_json(json!({"method": "tools/list"})))
        .respond_with(ResponseTemplate::new(404))
        .up_to_n_times(1)
        .mount(&mock)
        .await;
    mount_tools_list(&mock, SESSION).await;
    let pool = HttpPool::default();
    let server = http_server("remote", &mock);
    let result = pool
        .call(&server, "tools/list", json!({}), None)
        .await
        .unwrap();
    assert_eq!(result["tools"][0]["name"], "search");
    let initializes = methods_received(&mock)
        .await
        .into_iter()
        .filter(|(name, _)| name == "initialize")
        .count();
    assert_eq!(initializes, 2);
}

#[tokio::test]
async fn sse_bodies_are_parsed() {
    let mock = MockServer::start().await;
    mount_initialize(&mock, SESSION).await;
    let sse = "event: message\ndata: {\"jsonrpc\":\"2.0\",\"id\":3,\"result\":{\"ok\":true}}\n\n";
    Mock::given(method("POST"))
        .and(body_partial_json(json!({"method": "ping"})))
        .respond_with(ResponseTemplate::new(200).set_body_raw(sse, "text/event-stream"))
        .mount(&mock)
        .await;
    let pool = HttpPool::default();
    let result = pool
        .call(&http_server("remote", &mock), "ping", json!({}), None)
        .await
        .unwrap();
    assert_eq!(result["ok"], true);
}

#[tokio::test]
async fn unauthorized_asks_for_oauth() {
    let mock = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(401))
        .mount(&mock)
        .await;
    let pool = HttpPool::default();
    let error = pool
        .call(&http_server("canva", &mock), "tools/list", json!({}), None)
        .await
        .unwrap_err();
    assert_eq!(error, "OAUTH_REQUIRED:canva");
}

#[tokio::test]
async fn bearer_is_sent_unless_config_sets_authorization() {
    let mock = MockServer::start().await;
    Mock::given(method("POST"))
        .and(header("authorization", "Bearer tok-1"))
        .respond_with(rpc_ok(json!({"ok": 1})))
        .mount(&mock)
        .await;
    let pool = HttpPool::default();
    let server = http_server("remote", &mock);
    let result = pool
        .call(&server, "ping", json!({}), Some("tok-1"))
        .await
        .unwrap();
    assert_eq!(result["ok"], 1);
    let mut configured = http_server("other", &mock);
    configured
        .headers
        .insert("Authorization".into(), "Bearer static".into());
    let error = pool
        .call(&configured, "ping", json!({}), Some("tok-1"))
        .await
        .unwrap_err();
    assert!(error.starts_with("HTTP 404"), "{error}");
}

#[tokio::test]
async fn rpc_errors_and_insecure_urls_are_rejected() {
    let mock = MockServer::start().await;
    mount_initialize(&mock, SESSION).await;
    Mock::given(method("POST"))
        .and(body_partial_json(json!({"method": "tools/call"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(
            json!({"jsonrpc": "2.0", "id": 3, "error": {"code": -1, "message": "boom"}}),
        ))
        .mount(&mock)
        .await;
    let pool = HttpPool::default();
    let error = pool
        .call(&http_server("remote", &mock), "tools/call", json!({}), None)
        .await
        .unwrap_err();
    assert_eq!(error, "boom");
    let mut insecure = http_server("plain", &mock);
    insecure.url = Some("http://mcp.example.test/rpc".into());
    let error = pool
        .call(&insecure, "ping", json!({}), None)
        .await
        .unwrap_err();
    assert_eq!(error, ENDPOINT_POLICY_ERROR);
}

#[test]
fn rpc_text_picks_matching_sse_message_or_raw_preview() {
    let sse = "data: {\"id\":1,\"method\":\"note\"}\ndata: {\"id\":2,\"result\":7}\n";
    assert_eq!(parse_rpc_text(sse, 2)["result"], 7);
    let raw = parse_rpc_text(&"x".repeat(500), 1);
    assert_eq!(raw["raw"].as_str().unwrap().chars().count(), 160);
    assert!(parse_rpc_text("{broken", 1).get("raw").is_some());
}
