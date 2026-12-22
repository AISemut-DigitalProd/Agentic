use std::time::Duration;

use serde::Deserialize;

use super::{ReleaseInfo, ReleaseSource};

const FETCH_TIMEOUT: Duration = Duration::from_secs(10);
const VERSION_PREFIX: char = 'v';
const USER_AGENT: &str = "agentic-update-check";

#[derive(Deserialize)]
struct ReleasePayload {
    tag_name: String,
    #[serde(default)]
    body: Option<String>,
}

pub struct PrefetchedRelease(pub ReleaseInfo);

impl ReleaseSource for PrefetchedRelease {
    fn latest(&self) -> Result<ReleaseInfo, String> {
        Ok(self.0.clone())
    }
}

pub fn parse_release_json(text: &str) -> Result<ReleaseInfo, String> {
    let payload: ReleasePayload =
        serde_json::from_str(text).map_err(|error| format!("invalid release payload: {error}"))?;
    let version = payload
        .tag_name
        .trim_start_matches(VERSION_PREFIX)
        .to_string();
    if version.is_empty() {
        return Err("release has no version".to_string());
    }
    Ok(ReleaseInfo {
        version,
        notes: payload.body.unwrap_or_default(),
    })
}

pub async fn fetch_latest_release(url: &str) -> Result<ReleaseInfo, String> {
    let client = reqwest::Client::builder()
        .timeout(FETCH_TIMEOUT)
        .user_agent(USER_AGENT)
        .build()
        .map_err(|error| error.to_string())?;
    let response = client
        .get(url)
        .send()
        .await
        .and_then(|response| response.error_for_status())
        .map_err(|error| error.to_string())?;
    let text = response.text().await.map_err(|error| error.to_string())?;
    parse_release_json(&text)
}
