use std::time::Duration;

use serde::Serialize;
use serde_json::Value;

use super::provider::FiboAccess;
use super::request::{FiboRequest, validate_request};
use super::response::{extract_image_url, extract_structured_prompt};
use super::structured::build_structured_prompt;

pub const SCHEMA_ONLY: &str = "schema-only";
pub const SETUP_HINT: &str = "No FIBO API key found (set BRIA_API_TOKEN, FAL_KEY, or REPLICATE_API_TOKEN). Returned a validated FIBO JSON-native prompt ready for Bria/Fal/Replicate/ComfyUI; you can also render a live visual preview via render_html.";
const MIN_TIMEOUT_SECS: u64 = 10;
const MAX_TIMEOUT_SECS: u64 = 90;
const ERROR_DETAIL_CHARS: usize = 300;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FiboResult {
    pub image_url: Option<String>,
    pub structured_prompt: Value,
    pub provider: String,
    pub note: String,
}

pub async fn run_fibo(
    http: &reqwest::Client,
    access: Option<&FiboAccess>,
    request: &FiboRequest,
    timeout_secs: u64,
) -> Result<FiboResult, String> {
    validate_request(request)?;
    let structured_prompt = build_structured_prompt(request);
    let Some(access) = access else {
        return Ok(FiboResult {
            image_url: None,
            structured_prompt,
            provider: SCHEMA_ONLY.into(),
            note: SETUP_HINT.into(),
        });
    };
    let provider = access.provider;
    let body = provider.payload(&structured_prompt, request);
    let timeout = Duration::from_secs(timeout_secs.clamp(MIN_TIMEOUT_SECS, MAX_TIMEOUT_SECS));
    let response = post_json(http, access, &body, timeout).await?;
    let image_url = extract_image_url(&response);
    let note = match image_url {
        Some(_) => format!("FIBO image generated via {}.", provider.as_str()),
        None => format!(
            "FIBO request accepted by {}; the response carried no image URL yet (async job or provider error).",
            provider.as_str()
        ),
    };
    Ok(FiboResult {
        image_url,
        structured_prompt: extract_structured_prompt(&response).unwrap_or(structured_prompt),
        provider: provider.as_str().into(),
        note,
    })
}

async fn post_json(
    http: &reqwest::Client,
    access: &FiboAccess,
    body: &Value,
    timeout: Duration,
) -> Result<Value, String> {
    let (header, value) = access.provider.auth_header(&access.token);
    let response = http
        .post(&access.endpoint)
        .timeout(timeout)
        .header(header, value)
        .json(body)
        .send()
        .await
        .map_err(|error| format!("FIBO provider request failed: {}", error.without_url()))?;
    let status = response.status();
    let text = response.text().await.unwrap_or_default();
    if !status.is_success() {
        let detail: String = text.trim().chars().take(ERROR_DETAIL_CHARS).collect();
        return Err(format!("FIBO provider request failed ({status}): {detail}"));
    }
    serde_json::from_str(&text)
        .map_err(|error| format!("FIBO provider returned invalid JSON: {error}"))
}
