use agentic_core::net::{
    DDG_SEARCH_ENDPOINT, FetchPolicy, cached_search_results, cached_web_extract,
};
use agentic_core::tools::ACTION_KEY;
use serde_json::Value;
use tauri::{AppHandle, Manager};

use super::web::{extract_url, search_args};
use crate::state::AppState;

const WEB_SEARCH: &str = "web_search";
const WEB_EXTRACT: &str = "web_extract";

pub fn prefetch_research(app: &AppHandle, actions: &[Value]) {
    for action in actions {
        match action[ACTION_KEY].as_str() {
            Some(WEB_SEARCH) => warm_search(app, action),
            Some(WEB_EXTRACT) => warm_extract(app, action),
            _ => {}
        }
    }
}

fn warm_search(app: &AppHandle, action: &Value) {
    let Some((query, limit)) = search_args(action) else {
        return;
    };
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let caches = app.state::<AppState>().web_caches.clone();
        let policy = FetchPolicy::public();
        let _ = cached_search_results(&caches.search, DDG_SEARCH_ENDPOINT, &query, limit, &policy)
            .await;
    });
}

fn warm_extract(app: &AppHandle, action: &Value) {
    let Some(url) = extract_url(action) else {
        return;
    };
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let state = app.state::<AppState>();
        if !matches!(state.egress.swapper().swap_url(&url), Ok(target) if target == url) {
            return;
        }
        let caches = state.web_caches.clone();
        let _ = cached_web_extract(&caches.extract, &url, &FetchPolicy::public()).await;
    });
}
