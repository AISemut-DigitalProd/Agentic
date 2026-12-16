use reqwest::Client;
use serde_json::Value;

use super::exchange::refresh_token;
use super::store::TokenStore;
use crate::mcp::http_pool::HttpPool;
use crate::mcp::http_session::OAUTH_REQUIRED_PREFIX;
use crate::mcp::server::McpServer;

pub async fn authorized_call(
    pool: &HttpPool,
    client: &Client,
    store: &TokenStore,
    server: &McpServer,
    method: &str,
    params: Value,
) -> Result<Value, String> {
    let token = store.bearer(&server.name);
    let first = pool
        .call(server, method, params.clone(), token.as_deref())
        .await;
    let needs_auth = matches!(&first, Err(error) if error.starts_with(OAUTH_REQUIRED_PREFIX));
    if !needs_auth || refresh_token(client, store, &server.name).await.is_err() {
        return first;
    }
    pool.forget(&server.name).await;
    let renewed = store.bearer(&server.name);
    pool.call(server, method, params, renewed.as_deref()).await
}
