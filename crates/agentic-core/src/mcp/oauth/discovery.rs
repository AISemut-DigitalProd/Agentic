use reqwest::Client;
use serde_json::Value;
use url::Url;

use super::http::{get_json, resource_metadata_url};
use crate::mcp::endpoint::transport_url;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthServer {
    pub resource: String,
    pub authorization_endpoint: String,
    pub token_endpoint: String,
    pub registration_endpoint: String,
    pub scopes: Vec<String>,
}

pub async fn discover(client: &Client, mcp_url: &str) -> Result<AuthServer, String> {
    let endpoint = transport_url(mcp_url)?;
    let mut issuer_origin = endpoint.origin().ascii_serialization();
    let mut resource = mcp_url.to_string();
    let mut scopes = Vec::new();
    let metadata_url = resource_metadata_url(client, mcp_url).await?;
    if let Ok(metadata) = get_json(client, &metadata_url).await {
        if let Some(advertised) = metadata["resource"].as_str() {
            if transport_url(advertised)? != endpoint {
                return Err("OAuth resource does not match the configured MCP endpoint".into());
            }
            resource = advertised.to_string();
        }
        if let Some(server) = metadata["authorization_servers"][0].as_str() {
            issuer_origin = server.trim_end_matches('/').to_string();
        }
        scopes = crate::mcp::server::string_list(&metadata["scopes_supported"]);
    }
    let issuer = transport_url(&issuer_origin)?;
    let server_metadata = get_json(client, &server_metadata_url(&issuer)).await?;
    verify_issuer(&server_metadata, &issuer)?;
    Ok(AuthServer {
        resource,
        authorization_endpoint: endpoint_field(&server_metadata, "authorization_endpoint")?,
        token_endpoint: endpoint_field(&server_metadata, "token_endpoint")?,
        registration_endpoint: server_metadata["registration_endpoint"]
            .as_str()
            .ok_or("OAuth server does not support Dynamic Client Registration")?
            .to_string(),
        scopes,
    })
}

fn server_metadata_url(issuer: &Url) -> String {
    format!(
        "{}/.well-known/oauth-authorization-server{}",
        issuer.origin().ascii_serialization(),
        issuer.path().trim_end_matches('/')
    )
}

fn verify_issuer(metadata: &Value, issuer: &Url) -> Result<(), String> {
    let matches = metadata["issuer"]
        .as_str()
        .and_then(|value| transport_url(value).ok())
        .is_some_and(|value| value == *issuer);
    if matches {
        Ok(())
    } else {
        Err("OAuth metadata issuer does not match the authorization server".into())
    }
}

fn endpoint_field(metadata: &Value, key: &str) -> Result<String, String> {
    let value = metadata[key]
        .as_str()
        .ok_or_else(|| format!("{key} not found"))?;
    transport_url(value)?;
    Ok(value.to_string())
}
