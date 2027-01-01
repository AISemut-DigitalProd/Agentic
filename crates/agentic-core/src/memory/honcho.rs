use std::fs;
use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HonchoConfig {
    pub enabled: bool,
    pub base_url: String,
    pub workspace_id: String,
    pub peer_id: String,
    pub api_key: String,
    pub backend: String,
}

impl Default for HonchoConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            base_url: "https://api.honcho.dev/v2".into(),
            workspace_id: "mochi-default".into(),
            peer_id: "obiesan".into(),
            api_key: String::new(),
            backend: "sqlite_fts5".into(),
        }
    }
}

pub fn load_honcho_config(path: &Path) -> HonchoConfig {
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_honcho_config(path: &Path, cfg: &HonchoConfig) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let bytes = serde_json::to_vec_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(path, bytes).map_err(|e| e.to_string())
}

pub async fn honcho_store_message(cfg: &HonchoConfig, session_id: &str, content: &str) -> Result<String, String> {
    if !cfg.enabled || cfg.base_url.trim().is_empty() || cfg.api_key.trim().is_empty() {
        return Err("Honcho backend is not configured (set Base URL and API Key).".into());
    }
    let url = format!(
        "{}/workspaces/{}/sessions/{}/messages",
        cfg.base_url.trim_end_matches('/'),
        cfg.workspace_id.trim(),
        session_id.trim()
    );
    let client = reqwest::Client::builder().timeout(Duration::from_secs(12)).build().map_err(|e| e.to_string())?;
    let res = client
        .post(&url)
        .bearer_auth(cfg.api_key.trim())
        .json(&json!({ "peer_id": cfg.peer_id, "content": content }))
        .send()
        .await
        .map_err(|e| format!("Honcho network error: {e}"))?;
    if !res.status().is_success() {
        return Err(format!("Honcho HTTP {}", res.status().as_u16()));
    }
    Ok("Synced message to Honcho memory.".into())
}

pub async fn honcho_query(cfg: &HonchoConfig, query: &str) -> Result<String, String> {
    if !cfg.enabled || cfg.base_url.trim().is_empty() || cfg.api_key.trim().is_empty() {
        return Err("Honcho backend is not configured.".into());
    }
    let url = format!(
        "{}/workspaces/{}/peers/{}/chat",
        cfg.base_url.trim_end_matches('/'),
        cfg.workspace_id.trim(),
        cfg.peer_id.trim()
    );
    let client = reqwest::Client::builder().timeout(Duration::from_secs(15)).build().map_err(|e| e.to_string())?;
    let res = client
        .post(&url)
        .bearer_auth(cfg.api_key.trim())
        .json(&json!({ "query": query }))
        .send()
        .await
        .map_err(|e| format!("Honcho query error: {e}"))?;
    let status = res.status();
    let val: Value = res.json().await.unwrap_or(json!({}));
    if !status.is_success() {
        return Err(format!("Honcho HTTP {}: {}", status.as_u16(), val));
    }
    Ok(val["content"].as_str().or_else(|| val["response"].as_str()).unwrap_or(&val.to_string()).to_string())
}
