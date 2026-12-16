use reqwest::Client;
use tokio::task::JoinHandle;

use super::callback::CallbackServer;
use super::discovery::{AuthServer, discover};
use super::exchange::{CodeGrant, exchange_code, register_client};
use super::pages::result_page;
use super::pkce::{Pkce, random_state};
use super::store::TokenStore;
use crate::mcp::endpoint::transport_url;
use crate::mcp::server::McpServer;

pub const NOT_HTTP_SERVER: &str = "This MCP server is not a remote HTTP MCP";

pub struct OAuthFlow {
    pub auth_url: String,
    pub completion: JoinHandle<Result<(), String>>,
}

struct Pending {
    client: Client,
    store: TokenStore,
    server: String,
    auth: AuthServer,
    client_id: String,
    pkce: Pkce,
    state: String,
}

pub async fn start_oauth(
    client: &Client,
    server: &McpServer,
    store: &TokenStore,
) -> Result<OAuthFlow, String> {
    let mcp_url = server.url.as_deref().ok_or(NOT_HTTP_SERVER)?;
    let auth = discover(client, mcp_url).await?;
    let callback = CallbackServer::bind().await?;
    let client_id =
        register_client(client, &auth.registration_endpoint, &callback.redirect_uri).await?;
    let pending = Pending {
        client: client.clone(),
        store: store.clone(),
        server: server.name.clone(),
        auth,
        client_id,
        pkce: Pkce::generate()?,
        state: random_state()?,
    };
    let auth_url = authorization_url(&pending, &callback.redirect_uri)?;
    let completion = tokio::spawn(complete(pending, callback));
    Ok(OAuthFlow {
        auth_url,
        completion,
    })
}

fn authorization_url(pending: &Pending, redirect_uri: &str) -> Result<String, String> {
    let mut url = transport_url(&pending.auth.authorization_endpoint)?;
    {
        let mut query = url.query_pairs_mut();
        query.append_pair("response_type", "code");
        query.append_pair("client_id", &pending.client_id);
        query.append_pair("redirect_uri", redirect_uri);
        query.append_pair("state", &pending.state);
        query.append_pair("code_challenge", &pending.pkce.challenge);
        query.append_pair("code_challenge_method", "S256");
        query.append_pair("resource", &pending.auth.resource);
        if !pending.auth.scopes.is_empty() {
            query.append_pair("scope", &pending.auth.scopes.join(" "));
        }
    }
    Ok(url.to_string())
}

async fn complete(pending: Pending, callback: CallbackServer) -> Result<(), String> {
    let redirect_uri = callback.redirect_uri.clone();
    let hit = callback.wait_for_code(&pending.state).await?;
    let grant = CodeGrant {
        token_endpoint: &pending.auth.token_endpoint,
        code: &hit.code,
        redirect_uri: &redirect_uri,
        client_id: &pending.client_id,
        verifier: &pending.pkce.verifier,
        resource: &pending.auth.resource,
    };
    let saved = match exchange_code(&pending.client, &grant).await {
        Ok(token) => pending.store.save(&pending.server, &token),
        Err(error) => Err(error),
    };
    hit.respond(&result_page(&pending.server, saved.is_ok()))
        .await;
    saved
}
