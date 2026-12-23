use std::sync::Arc;
use std::sync::mpsc::Sender;

use agentic_core::agent::{CompletionEvent, McpRunner, MemoryEmbedder};
use agentic_core::goals::{GoalBoard, GoalStore};
use agentic_core::mcp::oauth::TokenStore;
use agentic_core::mcp::{
    LlmSampler, McpConfig, McpHub, SamplingHandler, StdioPool, ensure_default_servers,
};
use agentic_core::memory::EmbeddingConfig;
use agentic_core::replay::ReplayStore;
use agentic_core::settings::{AgentSettings, AppPaths, load_secrets};
use tauri::{AppHandle, Manager};

use super::panel_ui::emit_log;
use crate::state::AppState;

pub(super) fn goal_board(paths: &AppPaths) -> GoalBoard {
    GoalBoard::new(GoalStore::new(paths.goals_file()))
        .with_replay(ReplayStore::at(paths.replay_dir()))
}

pub(super) fn memory_embedder(
    app: &AppHandle,
    settings: &AgentSettings,
    http: &reqwest::Client,
    completions: &Sender<CompletionEvent>,
) -> Option<MemoryEmbedder> {
    let secrets = load_secrets(&app.state::<AppState>().paths);
    let config = EmbeddingConfig::from_settings(settings, &secrets)?;
    Some(MemoryEmbedder {
        http: http.clone(),
        config,
        handle: tauri::async_runtime::handle().inner().clone(),
        completions: completions.clone(),
    })
}

pub(super) fn mcp_runner(
    app: &AppHandle,
    completions: &Sender<CompletionEvent>,
    sampler: LlmSampler,
) -> McpRunner {
    let paths = app.state::<AppState>().paths.clone();
    if let Err(error) = ensure_default_servers(&paths) {
        emit_log(app, &format!("⚠ {error}"));
    }
    let stdio = StdioPool::new(Arc::new(SamplingHandler::new(Arc::new(sampler))));
    let hub =
        McpHub::new(McpConfig::new(paths.mcp_file()), TokenStore::new(paths)).with_stdio(stdio);
    McpRunner {
        hub: Arc::new(hub),
        handle: tauri::async_runtime::handle().inner().clone(),
        completions: completions.clone(),
    }
}
