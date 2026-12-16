use reqwest::Client;
use serde_json::json;

use super::http::{post_form, post_json};
use super::store::TokenStore;
use super::token::OAuthToken;

pub const CLIENT_DISPLAY_NAME: &str = "AISemut_Agentic";
const CANNOT_REFRESH: &str = "cannot refresh";

pub struct CodeGrant<'a> {
    pub token_endpoint: &'a str,
    pub code: &'a str,
    pub redirect_uri: &'a str,
    pub client_id: &'a str,
    pub verifier: &'a str,
    pub resource: &'a str,
}

pub async fn register_client(
    client: &Client,
    registration_endpoint: &str,
    redirect_uri: &str,
) -> Result<String, String> {
    let body = json!({
        "client_name": CLIENT_DISPLAY_NAME,
        "redirect_uris": [redirect_uri],
        "grant_types": ["authorization_code", "refresh_token"],
        "response_types": ["code"],
        "token_endpoint_auth_method": "none"
    });
    let reply = post_json(client, registration_endpoint, &body).await?;
    reply["client_id"]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| "Dynamic client registration did not return client_id".to_string())
}

pub async fn exchange_code(client: &Client, grant: &CodeGrant<'_>) -> Result<OAuthToken, String> {
    let fields = [
        ("grant_type", "authorization_code"),
        ("code", grant.code),
        ("redirect_uri", grant.redirect_uri),
        ("client_id", grant.client_id),
        ("code_verifier", grant.verifier),
        ("resource", grant.resource),
    ];
    let reply = post_form(client, grant.token_endpoint, &fields).await?;
    OAuthToken::from_response(&reply, grant.token_endpoint, grant.client_id, "")
}

pub async fn refresh_token(
    client: &Client,
    store: &TokenStore,
    server: &str,
) -> Result<(), String> {
    let current = store.load(server).ok_or("no saved token")?;
    if !current.can_refresh() {
        return Err(CANNOT_REFRESH.into());
    }
    let fields = [
        ("grant_type", "refresh_token"),
        ("refresh_token", current.refresh_token.as_str()),
        ("client_id", current.client_id.as_str()),
    ];
    let reply = post_form(client, &current.token_endpoint, &fields).await?;
    let token = OAuthToken::from_response(
        &reply,
        &current.token_endpoint,
        &current.client_id,
        &current.refresh_token,
    )?;
    store.save(server, &token)
}
