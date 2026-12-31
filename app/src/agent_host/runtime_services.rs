use std::sync::Arc;
use std::sync::mpsc::Sender;

use agentic_core::agent::{CompletionEvent, McpRunner, MemoryEmbedder};
use agentic_core::goals::{GoalBoard, GoalStore};
use agentic_core::mcp::oauth::TokenStore;
use agentic_core::mcp::{
    HttpOsvPort, LlmSampler, McpConfig, McpHub, OSV_CACHE_TTL, OsvCache, OsvGuard, SamplingHandler,
    StdioPool, cache_file, ensure_default_servers,
};
use agentic_core::memory::EmbeddingConfig;
use agentic_core::project_trust::{ProjectGate, ProjectTrust};
use agentic_core::replay::ReplayStore;
use agentic_core::settings::{AgentSettings, AppPaths, load_secrets};
use agentic_core::ui_text::{self, OSV_BLOCKED_LOG};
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

fn osv_guard(app: &AppHandle, paths: &AppPaths) -> Arc<OsvGuard> {
    let log_app = app.clone();
    let guard = OsvGuard::new(
        Arc::new(HttpOsvPort::default()),
        OsvCache::new(cache_file(paths), OSV_CACHE_TTL),
    )
    .with_block_listener(Arc::new(move |server: &str, detail: &str| {
        let line = ui_text::render(OSV_BLOCKED_LOG, &[("server", server), ("detail", detail)]);
        emit_log(&log_app, &line);
    }));
    Arc::new(guard)
}

pub(super) fn mcp_runner(
    app: &AppHandle,
    settings: &AgentSettings,
    completions: &Sender<CompletionEvent>,
    sampler: LlmSampler,
) -> McpRunner {
    let paths = app.state::<AppState>().paths.clone();
    if let Err(error) = ensure_default_servers(&paths) {
        emit_log(app, &format!("⚠ {error}"));
    }
    let mut stdio = StdioPool::new(Arc::new(SamplingHandler::new(Arc::new(sampler))));
    if settings.agent_mcp_osv_check {
        stdio = stdio.with_osv_guard(osv_guard(app, &paths));
    }
    let gate = ProjectGate::resolve(&ProjectTrust::for_paths(&paths), &paths.workspace_dir());
    let config = McpConfig::new(paths.mcp_file()).with_project_file(gate.mcp_file());
    let hub = McpHub::new(config, TokenStore::new(paths)).with_stdio(stdio);
    McpRunner {
        hub: Arc::new(hub),
        handle: tauri::async_runtime::handle().inner().clone(),
        completions: completions.clone(),
    }
}
