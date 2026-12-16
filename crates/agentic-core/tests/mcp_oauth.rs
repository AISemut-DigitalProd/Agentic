#[path = "support/http_server.rs"]
mod http_server;
#[path = "support/oauth_discovery.rs"]
mod oauth_discovery;
#[path = "support/oauth_tokens.rs"]
mod oauth_tokens;

use std::collections::HashMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;

use agentic_core::mcp::HttpPool;
use agentic_core::mcp::oauth::{
    OAuthToken, TokenStore, authorized_call, challenge_for, discover, start_oauth,
};
use agentic_core::settings::AppPaths;
use http_server::{http_server, rpc_ok};
use oauth_discovery::mount_discovery;
use oauth_tokens::{mount_token, token_request_body};
use reqwest::Client;
use serde_json::json;
use tempfile::TempDir;
use url::Url;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn store() -> (TempDir, TokenStore) {
    let dir = TempDir::new().unwrap();
    let store = TokenStore::new(AppPaths::at(dir.path()));
    (dir, store)
}

fn query(url: &str) -> HashMap<String, String> {
    Url::parse(url)
        .unwrap()
        .query_pairs()
        .into_owned()
        .collect()
}

fn form(body: &str) -> HashMap<String, String> {
    url::form_urlencoded::parse(body.as_bytes())
        .into_owned()
        .collect()
}

#[tokio::test]
async fn pkce_dcr_flow_saves_token_privately() {
    let mock = MockServer::start().await;
    mount_discovery(&mock, true).await;
    mount_token(&mock, "authorization_code", "at-1").await;
    let (dir, store) = store();
    let client = Client::new();
    let flow = start_oauth(&client, &http_server("canva", &mock), &store)
        .await
        .unwrap();
    let params = query(&flow.auth_url);
    assert!(
        flow.auth_url
            .starts_with(&format!("{}/authorize?", mock.uri()))
    );
    assert_eq!(params["client_id"], "cid-1");
    assert_eq!(params["code_challenge_method"], "S256");
    assert_eq!(params["resource"], format!("{}/mcp", mock.uri()));
    assert_eq!(params["scope"], "read write");
    let redirect = &params["redirect_uri"];
    let wrong = client
        .get(format!("{redirect}?code=c&state=bad"))
        .send()
        .await
        .unwrap();
    assert_eq!(wrong.status().as_u16(), 400);
    let page = client
        .get(format!("{redirect}?code=code-9&state={}", params["state"]))
        .send()
        .await
        .unwrap();
    assert!(page.text().await.unwrap().contains("MCP OAuth successful"));
    flow.completion.await.unwrap().unwrap();
    let sent = form(&token_request_body(&mock).await);
    assert_eq!(sent["code"], "code-9");
    assert_eq!(
        challenge_for(&sent["code_verifier"]),
        params["code_challenge"]
    );
    let saved = store.load("canva").unwrap();
    assert_eq!(saved.access_token, "at-1");
    assert_eq!(saved.client_id, "cid-1");
    let secrets = AppPaths::at(dir.path()).secrets_file();
    let mode = fs::metadata(&secrets).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
    assert!(!format!("{saved:?}").contains("at-1"));
}

#[tokio::test]
async fn discovery_requires_dynamic_registration() {
    let mock = MockServer::start().await;
    mount_discovery(&mock, false).await;
    let error = discover(&Client::new(), &format!("{}/mcp", mock.uri()))
        .await
        .unwrap_err();
    assert_eq!(
        error,
        "OAuth server does not support Dynamic Client Registration"
    );
}

#[tokio::test]
async fn stdio_servers_cannot_start_oauth() {
    let (_dir, store) = store();
    let mock = MockServer::start().await;
    let mut server = http_server("local", &mock);
    server.url = None;
    let error = start_oauth(&Client::new(), &server, &store).await.err();
    assert_eq!(
        error.as_deref(),
        Some("This MCP server is not a remote HTTP MCP")
    );
}

#[tokio::test]
async fn expired_token_is_refreshed_and_retried() {
    let mock = MockServer::start().await;
    mount_token(&mock, "refresh_token", "at-2").await;
    Mock::given(method("POST"))
        .and(path("/mcp"))
        .and(header("authorization", "Bearer at-2"))
        .respond_with(rpc_ok(json!({"tools": []})))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/mcp"))
        .respond_with(ResponseTemplate::new(401))
        .mount(&mock)
        .await;
    let (_dir, store) = store();
    let stale = OAuthToken {
        access_token: "at-1".into(),
        refresh_token: "rt-0".into(),
        token_endpoint: format!("{}/token", mock.uri()),
        client_id: "cid-1".into(),
        expires_at: 0,
    };
    store.save("remote", &stale).unwrap();
    let server = http_server("remote", &mock);
    let pool = HttpPool::default();
    let result = authorized_call(
        &pool,
        &Client::new(),
        &store,
        &server,
        "tools/list",
        json!({}),
    )
    .await
    .unwrap();
    assert_eq!(result["tools"], json!([]));
    assert_eq!(store.bearer("remote").as_deref(), Some("at-2"));
    assert_eq!(
        form(&token_request_body(&mock).await)["refresh_token"],
        "rt-0"
    );
}

#[tokio::test]
async fn missing_token_reports_oauth_required() {
    let mock = MockServer::start().await;
    mount_discovery(&mock, true).await;
    let (_dir, store) = store();
    let error = authorized_call(
        &HttpPool::default(),
        &Client::new(),
        &store,
        &http_server("canva", &mock),
        "tools/list",
        json!({}),
    )
    .await
    .unwrap_err();
    assert_eq!(error, "OAUTH_REQUIRED:canva");
    store.remove("canva").unwrap();
    assert!(!store.has_token("canva"));
}
