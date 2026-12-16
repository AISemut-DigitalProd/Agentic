use std::fmt;
use std::time::Duration;

use serde_json::{Value, json};

use crate::settings::{AgentSettings, Secrets};

pub const EMBED_SECRET_KEY: &str = "embed";
pub const EMBED_TIMEOUT: Duration = Duration::from_secs(20);
const EMBEDDINGS_PATH: &str = "/embeddings";
const REDACTED: &str = "[REDACTED]";

#[derive(Clone, PartialEq, Eq)]
pub struct EmbeddingConfig {
    pub base_url: String,
    pub model: String,
    pub api_key: Option<String>,
}

impl EmbeddingConfig {
    pub fn from_settings(settings: &AgentSettings, secrets: &Secrets) -> Option<Self> {
        let base_url = settings.embed_base.trim();
        let model = settings.embed_model.trim();
        if base_url.is_empty() || model.is_empty() {
            return None;
        }
        Some(Self {
            base_url: base_url.to_string(),
            model: model.to_string(),
            api_key: secrets.get(EMBED_SECRET_KEY).map(str::to_string),
        })
    }
}

impl fmt::Debug for EmbeddingConfig {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("EmbeddingConfig")
            .field("base_url", &self.base_url)
            .field("model", &self.model)
            .field("api_key", &self.api_key.as_ref().map(|_| REDACTED))
            .finish()
    }
}

pub async fn embed(
    http: &reqwest::Client,
    config: &EmbeddingConfig,
    texts: &[String],
) -> Result<Vec<Vec<f32>>, String> {
    if texts.is_empty() {
        return Ok(Vec::new());
    }
    let url = format!("{}{EMBEDDINGS_PATH}", config.base_url.trim_end_matches('/'));
    let mut request = http
        .post(url)
        .timeout(EMBED_TIMEOUT)
        .json(&json!({"model": config.model, "input": texts}));
    if let Some(key) = &config.api_key {
        request = request.bearer_auth(key);
    }
    let response = request
        .send()
        .await
        .map_err(|_| "Embeddings request could not reach the provider.".to_string())?;
    let status = response.status();
    let body: Value = response.json().await.unwrap_or(Value::Null);
    if !status.is_success() {
        return Err(http_error(status.as_u16(), &body, config.api_key.is_some()));
    }
    parse_vectors(&body, texts.len())
}

pub fn cosine(a: &[f32], b: &[f32]) -> f32 {
    let pairs = a.iter().zip(b);
    let dot: f32 = pairs.clone().map(|(x, y)| x * y).sum();
    let norm_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let norm_b: f32 = b.iter().map(|y| y * y).sum::<f32>().sqrt();
    if norm_a == 0.0 || norm_b == 0.0 {
        return 0.0;
    }
    dot / (norm_a * norm_b)
}

fn http_error(status: u16, body: &Value, has_key: bool) -> String {
    let detail = body["error"]["message"].as_str().unwrap_or("no details");
    let hint = if has_key {
        "check the embeddings API key"
    } else {
        "no embeddings API key is stored under \"embed\" in secrets.json"
    };
    format!("Embeddings request failed (HTTP {status}: {detail}); {hint}.")
}

fn parse_vectors(body: &Value, expected: usize) -> Result<Vec<Vec<f32>>, String> {
    let data = body["data"]
        .as_array()
        .ok_or("Embeddings response has no data.")?;
    let vectors: Vec<Vec<f32>> = data
        .iter()
        .map(|item| {
            item["embedding"]
                .as_array()
                .map(|values| {
                    values
                        .iter()
                        .filter_map(Value::as_f64)
                        .map(|v| v as f32)
                        .collect()
                })
                .unwrap_or_default()
        })
        .collect();
    if vectors.len() != expected || vectors.iter().any(Vec::is_empty) {
        return Err("Embeddings response is missing vectors.".into());
    }
    Ok(vectors)
}
