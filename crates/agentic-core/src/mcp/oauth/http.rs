use std::time::Duration;

use reqwest::{Client, RequestBuilder};
use serde_json::Value;
use url::form_urlencoded::Serializer;

use crate::mcp::endpoint::transport_url;
use crate::mcp::http_body::read_body;

pub const OAUTH_TIMEOUT: Duration = Duration::from_secs(15);
const JSON: &str = "application/json";
const FORM: &str = "application/x-www-form-urlencoded";

pub async fn get_json(client: &Client, url: &str) -> Result<Value, String> {
    let builder = client.get(transport_url(url)?);
    send_json(builder, url).await
}

pub async fn post_json(client: &Client, url: &str, body: &Value) -> Result<Value, String> {
    let builder = client.post(transport_url(url)?).json(body);
    send_json(builder, url).await
}

pub async fn post_form(
    client: &Client,
    url: &str,
    fields: &[(&str, &str)],
) -> Result<Value, String> {
    let body = Serializer::new(String::new()).extend_pairs(fields).finish();
    let builder = client
        .post(transport_url(url)?)
        .header("Content-Type", FORM)
        .body(body);
    send_json(builder, url).await
}

async fn send_json(builder: RequestBuilder, url: &str) -> Result<Value, String> {
    let response = builder
        .timeout(OAUTH_TIMEOUT)
        .header("Accept", JSON)
        .send()
        .await
        .map_err(|error| error.to_string())?;
    if !response.status().is_success() {
        return Err(format!("HTTP {} from {url}", response.status().as_u16()));
    }
    let text = read_body(response).await?;
    serde_json::from_str(&text).map_err(|error| error.to_string())
}

pub async fn resource_metadata_url(client: &Client, mcp_url: &str) -> Result<String, String> {
    let endpoint = transport_url(mcp_url)?;
    let probe = client
        .post(endpoint.clone())
        .timeout(OAUTH_TIMEOUT)
        .header("Accept", JSON)
        .send()
        .await;
    let advertised = probe.ok().and_then(|response| {
        let header = response.headers().get("www-authenticate")?.to_str().ok()?;
        quoted_param(header, "resource_metadata")
    });
    Ok(advertised.unwrap_or_else(|| {
        format!(
            "{}/.well-known/oauth-protected-resource{}",
            endpoint.origin().ascii_serialization(),
            endpoint.path()
        )
    }))
}

fn quoted_param(header: &str, name: &str) -> Option<String> {
    let marker = format!("{name}=\"");
    let start = header.find(&marker)? + marker.len();
    let rest = &header[start..];
    Some(rest[..rest.find('"')?].to_string())
}
