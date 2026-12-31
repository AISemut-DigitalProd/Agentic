use reqwest::header::{CONTENT_TYPE, LOCATION};
use reqwest::{Client, Response, Url, redirect};
use tokio::time::Instant;

use super::body::read_limited;
use super::policy::FetchPolicy;
use super::target::{Pinned, checked_port, pin_address};

const USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36";
const TEXT_MIME_PREFIX: &str = "text/";
const TEXT_MIMES: [&str; 3] = [
    "application/json",
    "application/xhtml+xml",
    "application/xml",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FetchedText {
    pub url: String,
    pub content_type: String,
    pub body: String,
}

pub async fn fetch_text(raw_url: &str, policy: &FetchPolicy) -> Result<FetchedText, String> {
    let mut url = Url::parse(raw_url.trim()).map_err(|_| "Invalid research URL")?;
    let deadline = Instant::now() + policy.timeout;
    for _ in 0..=policy.max_redirects {
        url.set_fragment(None);
        let response = request(&url, policy, deadline).await?;
        if response.status().is_redirection() {
            url = redirect_target(&url, &response)?;
            continue;
        }
        return accept(url, response, policy).await;
    }
    Err("Too many research redirects".into())
}

async fn request(url: &Url, policy: &FetchPolicy, deadline: Instant) -> Result<Response, String> {
    let port = checked_port(url, policy)?;
    let pinned = pin_address(url, port, policy).await?;
    let remaining = deadline.saturating_duration_since(Instant::now());
    if remaining.is_zero() {
        return Err("Research request timed out".into());
    }
    pinned_client(&pinned, remaining)?
        .get(url.clone())
        .send()
        .await
        .map_err(|_| "Research request failed or exceeded the size limit".to_string())
}

fn pinned_client(pinned: &Pinned, timeout: std::time::Duration) -> Result<Client, String> {
    let mut builder = Client::builder()
        .redirect(redirect::Policy::none())
        .no_proxy()
        .timeout(timeout)
        .user_agent(USER_AGENT);
    if let Some(domain) = &pinned.domain {
        builder = builder.resolve(domain, pinned.address);
    }
    builder.build().map_err(|error| error.to_string())
}

fn redirect_target(url: &Url, response: &Response) -> Result<Url, String> {
    let location = response
        .headers()
        .get(LOCATION)
        .and_then(|value| value.to_str().ok())
        .ok_or("Missing redirect location")?;
    url.join(location)
        .map_err(|_| "Invalid research redirect".to_string())
}

async fn accept(url: Url, response: Response, policy: &FetchPolicy) -> Result<FetchedText, String> {
    let status = response.status();
    if !status.is_success() {
        return Err(format!("Research returned HTTP {}", status.as_u16()));
    }
    let content_type = mime(&response);
    if !is_text(&content_type) {
        return Err("Research response is not a supported text document".into());
    }
    let bytes = read_limited(response, policy.max_body_bytes).await?;
    Ok(FetchedText {
        url: url.to_string(),
        content_type,
        body: String::from_utf8_lossy(&bytes).into_owned(),
    })
}

fn mime(response: &Response) -> String {
    response
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase()
}

fn is_text(mime: &str) -> bool {
    mime.starts_with(TEXT_MIME_PREFIX) || TEXT_MIMES.contains(&mime)
}
