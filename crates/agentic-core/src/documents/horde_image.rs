use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::free_image::{concise_prompt, free_image_dimensions};
use super::image_generation::{ImageRequest, ImageResponse};

const HORDE_API: &str = "https://aihorde.net/api/v2";
const ANONYMOUS_KEY: &str = "0000000000";
const CLIENT_AGENT: &str = "aisemut-agentic:1:anonymous";
const HORDE_MODELS: [&str; 1] = ["AlbedoBase XL (SDXL)"];
const NEGATIVE_PROMPT: &str = "blurry, deformed, extra limbs, bad anatomy, text, watermark, logo";
const NEGATIVE_SEPARATOR: &str = " ### ";
const STEPS: u32 = 25;
const MAX_ANONYMOUS_SIDE: u32 = 1024;
const SIDE_STEP: u32 = 64;
const POLL_INTERVAL: Duration = Duration::from_secs(5);
const MAX_WAIT: Duration = Duration::from_secs(240);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(90);
const TIMEOUT_ERROR: &str = "the AI Horde queue did not finish in time";
const IMPOSSIBLE_ERROR: &str = "no AI Horde worker can take this request";
const MISSING_IMAGE_ERROR: &str = "the AI Horde response has no image";

fn horde_side(side: u32) -> u32 {
    let capped = side.min(MAX_ANONYMOUS_SIDE);
    (capped / SIDE_STEP).max(1) * SIDE_STEP
}

pub fn horde_payload(request: &ImageRequest) -> Value {
    let (width, height) = free_image_dimensions(request.size.as_deref());
    json!({
        "prompt": format!("{}{NEGATIVE_SEPARATOR}{NEGATIVE_PROMPT}", concise_prompt(&request.prompt)),
        "params": {
            "width": horde_side(width),
            "height": horde_side(height),
            "steps": STEPS,
            "n": 1
        },
        "models": HORDE_MODELS,
        "r2": true
    })
}

async fn call(builder: reqwest::RequestBuilder) -> Result<Value, String> {
    builder
        .header("apikey", ANONYMOUS_KEY)
        .header("Client-Agent", CLIENT_AGENT)
        .timeout(REQUEST_TIMEOUT)
        .send()
        .await
        .map_err(|error| format!("AI Horde request failed: {}", error.without_url()))?
        .json()
        .await
        .map_err(|error| format!("AI Horde response is not JSON: {}", error.without_url()))
}

async fn submit(http: &reqwest::Client, request: &ImageRequest) -> Result<String, String> {
    let body = call(
        http.post(format!("{HORDE_API}/generate/async"))
            .json(&horde_payload(request)),
    )
    .await?;
    body["id"]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| format!("AI Horde refused the request: {}", body["message"]))
}

async fn wait_until_done(http: &reqwest::Client, id: &str) -> Result<(), String> {
    let started = Instant::now();
    while started.elapsed() < MAX_WAIT {
        tokio::time::sleep(POLL_INTERVAL).await;
        let check = call(http.get(format!("{HORDE_API}/generate/check/{id}"))).await?;
        if check["done"].as_bool() == Some(true) {
            return Ok(());
        }
        if check["is_possible"].as_bool() == Some(false) || check["faulted"].as_bool() == Some(true)
        {
            return Err(IMPOSSIBLE_ERROR.to_string());
        }
        let estimated = Duration::from_secs(check["wait_time"].as_u64().unwrap_or_default());
        if started.elapsed() + estimated > MAX_WAIT {
            return Err(TIMEOUT_ERROR.to_string());
        }
    }
    Err(TIMEOUT_ERROR.to_string())
}

async fn download(http: &reqwest::Client, id: &str) -> Result<Vec<u8>, String> {
    let status = call(http.get(format!("{HORDE_API}/generate/status/{id}"))).await?;
    let url = status["generations"][0]["img"]
        .as_str()
        .ok_or(MISSING_IMAGE_ERROR)?;
    let bytes = http
        .get(url)
        .timeout(DOWNLOAD_TIMEOUT)
        .send()
        .await
        .map_err(|error| format!("AI Horde download failed: {}", error.without_url()))?
        .bytes()
        .await
        .map_err(|error| format!("AI Horde download failed: {}", error.without_url()))?;
    Ok(bytes.to_vec())
}

async fn cancel(http: &reqwest::Client, id: &str) {
    let _ = call(http.delete(format!("{HORDE_API}/generate/status/{id}"))).await;
}

pub async fn request_horde_image(
    http: &reqwest::Client,
    request: &ImageRequest,
) -> Result<ImageResponse, String> {
    let id = submit(http, request).await?;
    if let Err(error) = wait_until_done(http, &id).await {
        cancel(http, &id).await;
        return Err(error);
    }
    Ok(ImageResponse {
        images: vec![download(http, &id).await?],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_keeps_anonymous_limits_and_adds_a_negative_prompt() {
        let mut request = ImageRequest::new("An orange cat reading a book.");
        request.size = Some("2000x700".into());
        let payload = horde_payload(&request);
        assert_eq!(payload["params"]["width"], MAX_ANONYMOUS_SIDE);
        assert_eq!(payload["params"]["height"], 640);
        let prompt = payload["prompt"].as_str().unwrap();
        assert!(prompt.starts_with("An orange cat reading a book."));
        assert!(prompt.ends_with(NEGATIVE_PROMPT));
    }
}
