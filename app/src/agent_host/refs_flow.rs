use agentic_core::context_refs::{
    ContextPorts, ExpandedMessage, GitDiffPort, WebUrlPort, expand_references, parse_references,
};
use agentic_core::settings::load_settings;
use agentic_core::ui_text::tr_render;
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::ops::resume_chat;
use super::panel_ui::emit_log;
use crate::state::AppState;

const REFS_DONE_KEY: &str = "refsDone";
const REFS_CONTEXT_KEY: &str = "refsContext";
const FALLBACK_CONTEXT_TOKENS: usize = 32_000;

pub fn defer_for_references(app: &AppHandle, payload: &Value) -> bool {
    if payload[REFS_DONE_KEY].as_bool().unwrap_or(false) {
        return false;
    }
    let text = payload["text"].as_str().unwrap_or_default();
    if parse_references(text).is_empty() {
        return false;
    }
    let app = app.clone();
    let payload = payload.clone();
    tauri::async_runtime::spawn(async move {
        let expanded = expand(&app, payload["text"].as_str().unwrap_or_default()).await;
        log_outcome(&app, &expanded);
        let mut payload = payload;
        payload[REFS_DONE_KEY] = json!(true);
        payload[REFS_CONTEXT_KEY] = json!(expanded.attached_context());
        resume_chat(&app, &payload);
    });
    true
}

pub fn references_context(payload: &Value) -> &str {
    payload[REFS_CONTEXT_KEY].as_str().unwrap_or_default()
}

pub fn join_context(system_extra: &str, references: &str) -> String {
    [system_extra, references]
        .iter()
        .filter(|part| !part.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join("\n\n")
}

async fn expand(app: &AppHandle, text: &str) -> ExpandedMessage {
    let paths = &app.state::<AppState>().paths;
    let workspace = paths.workspace_dir();
    let diff = GitDiffPort::new(workspace.clone());
    let ports = ContextPorts {
        diff: &diff,
        url: &WebUrlPort,
    };
    let tokens = context_tokens(app);
    expand_references(text, &workspace, tokens, &ports).await
}

fn context_tokens(app: &AppHandle) -> usize {
    let settings = load_settings(&app.state::<AppState>().paths);
    settings
        .models
        .iter()
        .map(|model| model.effective_context() as usize)
        .min()
        .unwrap_or(FALLBACK_CONTEXT_TOKENS)
}

fn log_outcome(app: &AppHandle, expanded: &ExpandedMessage) {
    for warning in &expanded.warnings {
        emit_log(app, &tr_render("refs_warning_log", &[("warning", warning)]));
    }
    if expanded.expanded == 0 {
        return;
    }
    let count = expanded.expanded.to_string();
    emit_log(app, &tr_render("refs_attached_log", &[("count", &count)]));
}
