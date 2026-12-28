use std::time::Instant;

use agentic_core::agent::{ActionOutcome, web_observation};
use agentic_core::net::{
    DDG_SEARCH_ENDPOINT, DEFAULT_SEARCH_LIMIT, EMPTY_SEARCH_QUERY, FetchPolicy,
    INVALID_EXTRACT_URL, cached_web_search_report, valid_extract_url,
};
use agentic_core::vault::guarded_cached_web_extract;
use serde_json::Value;
use tauri::Manager;

use super::completion::send_when_ready;
use crate::agent_host::PageExecutor;
use crate::agent_host::panel_ui::emit_log;
use crate::state::AppState;

const FETCH_DONE_LOG: &str = "🌐 Background fetch selesai";

pub(super) fn search_args(action: &Value) -> Option<(String, usize)> {
    let query = action["query"].as_str()?.trim().to_string();
    if query.is_empty() {
        return None;
    }
    let limit = action["limit"].as_u64().unwrap_or(DEFAULT_SEARCH_LIMIT) as usize;
    Some((query, limit))
}

pub(super) fn extract_url(action: &Value) -> Option<String> {
    let url = action["url"].as_str()?.trim().to_string();
    valid_extract_url(&url).then_some(url)
}

pub fn web_search(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let Some((query, limit)) = search_args(action) else {
        return immediate(EMPTY_SEARCH_QUERY);
    };
    executor.log(&format!("🌐 web_search (background): {query}"));
    let app = executor.app.clone();
    send_when_ready(executor.completions.clone(), async move {
        let caches = app.state::<AppState>().web_caches.clone();
        let report = cached_web_search_report(
            &caches.search,
            DDG_SEARCH_ENDPOINT,
            &query,
            limit,
            &FetchPolicy::public(),
        )
        .await;
        emit_log(&app, FETCH_DONE_LOG);
        web_observation(report, Instant::now())
    });
    ActionOutcome::Async
}

pub fn web_extract(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let Some(url) = extract_url(action) else {
        return immediate(INVALID_EXTRACT_URL);
    };
    executor.log(&format!("📄 web_extract (background): {url}"));
    let app = executor.app.clone();
    send_when_ready(executor.completions.clone(), async move {
        let state = app.state::<AppState>();
        let swapper = state.egress.swapper();
        let caches = state.web_caches.clone();
        let report =
            guarded_cached_web_extract(&swapper, &caches.extract, &url, &FetchPolicy::public())
                .await;
        emit_log(&app, FETCH_DONE_LOG);
        web_observation(report, Instant::now())
    });
    ActionOutcome::Async
}

fn immediate(message: &str) -> ActionOutcome {
    ActionOutcome::Continue {
        observation: message.to_string(),
    }
}
