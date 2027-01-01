use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::Value;

use super::completion_parse::http_error;
use super::model_spec::ModelSpec;
use super::transport::{CONNECT_TIMEOUT, REQUEST_TIMEOUT};

const MODELS_PATH: &str = "/models";
const PROPS_PATH: &str = "/props";
const API_VERSION_SUFFIX: &str = "/v1";
const IMAGE_MODALITY: &str = "image";
const SUCCESS_STATUSES: std::ops::Range<u16> = 200..300;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EndpointCapabilities {
    pub model_ids: Vec<String>,
    pub context_tokens: Option<u32>,
    pub vision: bool,
    pub total_slots: Option<usize>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderModelInfo {
    pub id: String,
    pub context_tokens: u32,
    pub vision: bool,
}

pub async fn fetch_provider_models(
    base_url: &str,
    api_key: &str,
) -> Result<Vec<ProviderModelInfo>, String> {
    let base = base_url.trim().trim_end_matches('/');
    if base.is_empty() {
        return Err("Model URL is required.".to_string());
    }
    let http = reqwest::Client::builder()
        .connect_timeout(CONNECT_TIMEOUT)
        .build()
        .map_err(|error| error.to_string())?;
    let payload = get_json(&http, &format!("{base}{MODELS_PATH}"), api_key).await?;
    let rows = payload["data"].as_array().cloned().unwrap_or_default();
    let mut by_id: BTreeMap<String, ProviderModelInfo> = BTreeMap::new();
    for row in &rows {
        let Some(id) = row["id"].as_str().map(str::trim).filter(|s| !s.is_empty()) else {
            continue;
        };
        let probe = ModelSpec {
            model: id.to_string(),
            ..ModelSpec::default()
        };
        let info = ProviderModelInfo {
            id: id.to_string(),
            context_tokens: context_from_model(row).unwrap_or(0),
            vision: model_accepts_images(row) || probe.effective_vision(),
        };
        by_id.entry(id.to_string()).or_insert(info);
    }
    Ok(by_id.into_values().collect())
}

pub async fn probe_capabilities(
    http: &reqwest::Client,
    base_url: &str,
    api_key: &str,
) -> Result<EndpointCapabilities, String> {
    let base = base_url.trim_end_matches('/');
    let models = get_json(http, &format!("{base}{MODELS_PATH}"), api_key).await?;
    let rows = models["data"].as_array().cloned().unwrap_or_default();
    let mut caps = EndpointCapabilities {
        model_ids: rows
            .iter()
            .filter_map(|row| row["id"].as_str().map(str::to_string))
            .collect(),
        context_tokens: rows.iter().find_map(context_from_model),
        vision: rows.iter().any(model_accepts_images),
        total_slots: None,
    };
    let server_root = base.strip_suffix(API_VERSION_SUFFIX).unwrap_or(base);
    if let Ok(props) = get_json(http, &format!("{server_root}{PROPS_PATH}"), api_key).await {
        caps.total_slots = props["total_slots"]
            .as_u64()
            .and_then(|n| usize::try_from(n).ok());
        caps.vision |= props["modalities"]["vision"].as_bool().unwrap_or(false);
    }
    Ok(caps)
}

pub fn apply_capabilities(spec: &mut ModelSpec, caps: &EndpointCapabilities) {
    if spec.context_tokens == 0 {
        spec.context_tokens = caps.context_tokens.unwrap_or(0);
    }
    if !spec.vision {
        spec.vision = caps.vision;
    }
}

fn context_from_model(row: &Value) -> Option<u32> {
    row["meta"]["n_ctx"]
        .as_u64()
        .or_else(|| row["context_length"].as_u64())
        .and_then(|n| u32::try_from(n).ok())
}

fn model_accepts_images(row: &Value) -> bool {
    row["architecture"]["input_modalities"]
        .as_array()
        .is_some_and(|items| items.iter().any(|m| m.as_str() == Some(IMAGE_MODALITY)))
}

async fn get_json(http: &reqwest::Client, url: &str, api_key: &str) -> Result<Value, String> {
    let mut request = http.get(url).timeout(REQUEST_TIMEOUT);
    if !api_key.is_empty() {
        request = request.bearer_auth(api_key);
    }
    let response = request
        .send()
        .await
        .map_err(|error| error.without_url().to_string())?;
    let status = response.status().as_u16();
    let body = response
        .text()
        .await
        .map_err(|error| error.without_url().to_string())?;
    if !SUCCESS_STATUSES.contains(&status) {
        return Err(http_error(status, &body).message);
    }
    serde_json::from_str(&body).map_err(|error| error.to_string())
}
