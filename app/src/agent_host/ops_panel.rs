use agentic_core::llm::ModelSpec;
use agentic_core::settings::load_settings;
use agentic_core::ui_text::OUTPUT_OPEN_FAILED;
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::AgentHost;
use super::cli_models::selectable_models;
use super::panel_ui::{emit, emit_log};
use super::thread_ops::{load_thread, recent_prompts, start_new_thread};
use crate::state::AppState;
use crate::tabs::open_tab;

const MODELS_EVENT: &str = "agentModels";
const TABS_EVENT: &str = "agentTabsRender";
const HISTORY_EVENT: &str = "agentHistoryRender";
const TAB_TITLE_LIMIT: usize = 60;
const FIRST_TAB_INDEX: usize = 1;

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    match op {
        "agentModels" => emit(app, MODELS_EVENT, model_labels(app)),
        "agentTabs" => emit(app, TABS_EVENT, tab_entries(app)),
        "histList" => emit(app, HISTORY_EVENT, recent_prompts(app)),
        "agentNew" => start_new_thread(app),
        "agentCompact" => compact_session(app),
        "agentLoadThread" => load_thread(app, payload["id"].as_str().unwrap_or_default()),
        "agentOpenOutput" => open_output(app, payload["url"].as_str().unwrap_or_default()),
        "agentReady" => {}
        _ => return false,
    }
    true
}

fn compact_session(app: &AppHandle) {
    let host = app.state::<AgentHost>();
    let mut guard = host.runtime();
    let Some(runtime) = guard.as_mut() else {
        return;
    };
    if !runtime.compact_now() {
        emit_log(app, "Context is already compact.");
    }
}

fn model_labels(app: &AppHandle) -> Vec<String> {
    selectable_models(&load_settings(&app.state::<AppState>().paths))
        .into_iter()
        .filter(ModelSpec::is_configured)
        .map(|model| model.label)
        .collect()
}

fn tab_entries(app: &AppHandle) -> Vec<Value> {
    let state = app.state::<AppState>();
    let registry = state.registry();
    registry
        .tabs()
        .iter()
        .enumerate()
        .map(|(position, tab)| {
            json!({
                "index": position + FIRST_TAB_INDEX,
                "title": tab.title.chars().take(TAB_TITLE_LIMIT).collect::<String>(),
                "url": tab.url,
            })
        })
        .collect()
}

fn open_output(app: &AppHandle, url: &str) {
    if url.is_empty() {
        return;
    }
    if open_tab(app, url).is_err() {
        emit_log(app, OUTPUT_OPEN_FAILED);
    }
}
