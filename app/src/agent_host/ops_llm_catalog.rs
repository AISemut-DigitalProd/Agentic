use agentic_core::models_registry::catalog_entries;
use agentic_core::settings::AppPaths;
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::AgentHost;
use super::panel_ui::emit;
use crate::state::AppState;

const CATALOG_EVENT: &str = "llmCatalog";
const DEFAULT_LIMIT: u64 = 50;
const MAX_LIMIT: u64 = 200;
const UNAVAILABLE_MESSAGE: &str = "Model catalog is unavailable. Check your internet connection.";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    if op != "llmModelCatalog" {
        return false;
    }
    let query = payload["query"].as_str().unwrap_or_default().to_string();
    let limit = payload["limit"]
        .as_u64()
        .unwrap_or(DEFAULT_LIMIT)
        .min(MAX_LIMIT) as usize;
    let refresh = payload["refresh"].as_bool().unwrap_or(false);
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let paths = app.state::<AppState>().paths.clone();
        let result = load_catalog(&app, &paths, &query, limit, refresh).await;
        emit(&app, CATALOG_EVENT, result);
    });
    true
}

async fn load_catalog(
    app: &AppHandle,
    paths: &AppPaths,
    query: &str,
    limit: usize,
    refresh: bool,
) -> Value {
    let registry = app.state::<AgentHost>().llm_services().registry(paths);
    let snapshot = if refresh {
        registry.force_refresh().await
    } else {
        registry.registry().await
    };
    let Some(snapshot) = snapshot else {
        return json!({ "ok": false, "error": UNAVAILABLE_MESSAGE, "models": [] });
    };
    json!({
        "ok": true,
        "error": null,
        "models": catalog_entries(&snapshot, query, limit),
    })
}
