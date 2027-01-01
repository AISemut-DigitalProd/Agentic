use std::thread;
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};
use tokio::runtime::Handle;

use super::free_image::request_free_image;
use super::horde_image::request_horde_image;
use super::image_generation::{ImageGenerator, ImageRequest, ImageResponse};
use super::image_provider::ImageProvider;

const GENERATIONS_PATH: &str = "/images/generations";
const RESPONSE_FORMAT: &str = "b64_json";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(180);
const WORKER_PANIC_ERROR: &str = "the image request worker stopped unexpectedly";
const MISSING_DATA_ERROR: &str = "the image provider response has no image data";

#[derive(Clone)]
pub struct HttpImageGenerator {
    http: reqwest::Client,
    handle: Handle,
}

impl HttpImageGenerator {
    pub fn new(http: reqwest::Client, handle: Handle) -> Self {
        Self { http, handle }
    }

    async fn request_keyless(
        &self,
        provider: &ImageProvider,
        request: &ImageRequest,
    ) -> Result<ImageResponse, String> {
        match request_horde_image(&self.http, request).await {
            Ok(response) => Ok(response),
            Err(_) => request_free_image(&self.http, provider, request).await,
        }
    }

    async fn request(
        &self,
        provider: &ImageProvider,
        request: &ImageRequest,
    ) -> Result<ImageResponse, String> {
        if provider.is_free() {
            return self.request_keyless(provider, request).await;
        }
        let url = format!(
            "{}{GENERATIONS_PATH}",
            provider.base_url.trim_end_matches('/')
        );
        let mut builder = self
            .http
            .post(url)
            .timeout(REQUEST_TIMEOUT)
            .json(&payload(provider, request));
        if !provider.api_key.is_empty() {
            builder = builder.bearer_auth(&provider.api_key);
        }
        let response = builder
            .send()
            .await
            .map_err(|error| format!("image request failed: {}", error.without_url()))?;
        let status = response.status();
        let body: Value = response.json().await.map_err(|error| {
            format!("image response is not valid JSON: {}", error.without_url())
        })?;
        if !status.is_success() {
            return Err(format!(
                "image provider returned {status}: {}",
                body["error"]["message"]
            ));
        }
        decode_images(&body)
    }
}

fn payload(provider: &ImageProvider, request: &ImageRequest) -> Value {
    let mut body = json!({
        "model": provider.model,
        "prompt": request.prompt,
        "n": request.count,
        "response_format": RESPONSE_FORMAT,
    });
    if let Some(size) = &request.size {
        body["size"] = json!(size);
    }
    body
}

fn decode_images(body: &Value) -> Result<ImageResponse, String> {
    let entries = body["data"].as_array().ok_or(MISSING_DATA_ERROR)?;
    let images = entries
        .iter()
        .map(|entry| {
            let encoded = entry[RESPONSE_FORMAT].as_str().ok_or(MISSING_DATA_ERROR)?;
            STANDARD
                .decode(encoded)
                .map_err(|error| format!("image data is not valid base64: {error}"))
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok(ImageResponse { images })
}

impl ImageGenerator for HttpImageGenerator {
    fn generate(
        &self,
        provider: &ImageProvider,
        request: &ImageRequest,
    ) -> Result<ImageResponse, String> {
        thread::scope(|scope| {
            scope
                .spawn(|| self.handle.block_on(self.request(provider, request)))
                .join()
                .unwrap_or_else(|_| Err(WORKER_PANIC_ERROR.to_string()))
        })
    }
}
