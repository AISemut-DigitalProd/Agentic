use std::time::Instant;

use agentic_core::agent::{ActionOutcome, web_observation};
use agentic_core::net::{
    DDG_SEARCH_ENDPOINT, DEFAULT_SEARCH_LIMIT, EMPTY_SEARCH_QUERY, FetchPolicy,
    INVALID_EXTRACT_URL, valid_extract_url, web_search_report,
};
use agentic_core::vault::guarded_web_extract;
use serde_json::Value;
use tauri::Manager;

use super::completion::send_when_ready;
use crate::agent_host::PageExecutor;
use crate::agent_host::panel_ui::emit_log;
use crate::state::AppState;

const FETCH_DONE_LOG: &str = "🌐 Background fetch selesai";

pub fn web_search(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let query = action["query"]
        .as_str()
        .unwrap_or_default()
        .trim()
        .to_string();
    if query.is_empty() {
        return immediate(EMPTY_SEARCH_QUERY);
    }
    let limit = action["limit"].as_u64().unwrap_or(DEFAULT_SEARCH_LIMIT) as usize;
    executor.log(&format!("🌐 web_search (background): {query}"));
    let app = executor.app.clone();
    send_when_ready(executor.completions.clone(), async move {
        let policy = FetchPolicy::public();
        let report = web_search_report(DDG_SEARCH_ENDPOINT, &query, limit, &policy).await;
        emit_log(&app, FETCH_DONE_LOG);
        web_observation(report, Instant::now())
    });
    ActionOutcome::Async
}

pub fn web_extract(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let url = action["url"]
        .as_str()
        .unwrap_or_default()
        .trim()
        .to_string();
    if !valid_extract_url(&url) {
        return immediate(INVALID_EXTRACT_URL);
    }
    executor.log(&format!("📄 web_extract (background): {url}"));
    let app = executor.app.clone();
    send_when_ready(executor.completions.clone(), async move {
        let swapper = app.state::<AppState>().egress.swapper();
        let report = guarded_web_extract(&swapper, &url, &FetchPolicy::public()).await;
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
