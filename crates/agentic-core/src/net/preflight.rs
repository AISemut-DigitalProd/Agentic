use reqwest::Url;

use super::policy::FetchPolicy;
use super::target::{checked_port, pin_address};

pub async fn policy_allows(raw_url: &str, policy: &FetchPolicy) -> Result<(), String> {
    let url = Url::parse(raw_url.trim()).map_err(|_| "Invalid research URL")?;
    let port = checked_port(&url, policy)?;
    pin_address(&url, port, policy).await.map(|_| ())
}
