mod actions;
mod delegate_setup;
mod executor;
mod harness_setup;
mod hydrate;
mod integrations_setup;
mod local_clock;
pub mod mentions;
mod models;
pub mod ops;
mod page_events;
pub(crate) mod panel_ui;
pub(crate) mod ops_bookmarks;
mod ops_mcp;
mod ops_memory;
mod ops_pages;
mod ops_pages_approvals;
mod ops_pages_history;
mod ops_pages_memory;
mod ops_pages_runs;
mod ops_pages_usage;
mod ops_panel;
mod session;
mod thread_ops;
mod ticker;

use std::sync::mpsc::Sender;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

use agentic_core::agent::{AgentRuntime, CompletionEvent, PageAwareLlm, StreamSink};
use serde_json::Value;
use session::PanelSession;
use tauri::AppHandle;

pub use actions::{NAVIGATE_SETTLE, action_wait, is_failed_snippet};
pub use agentic_core::approval::is_web_url;
pub use executor::PageExecutor;
pub use panel_ui::PanelUi;

pub type HostRuntime = AgentRuntime<PageExecutor, PageAwareLlm, PanelUi>;

#[derive(Default)]
pub struct AgentHost {
    runtime: Mutex<Option<HostRuntime>>,
    setup_error: Mutex<Option<String>>,
    stream: OnceLock<StreamSink>,
    completions: OnceLock<Sender<CompletionEvent>>,
    last_hydrate: Mutex<Value>,
    session: Mutex<PanelSession>,
}

impl AgentHost {
    pub fn runtime(&self) -> MutexGuard<'_, Option<HostRuntime>> {
        self.runtime.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn setup_error(&self) -> Option<String> {
        self.setup_error
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub fn session(&self) -> MutexGuard<'_, PanelSession> {
        self.session.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn completions(&self) -> Option<Sender<CompletionEvent>> {
        self.completions.get().cloned()
    }

    fn install(&self, runtime: HostRuntime, completions: Sender<CompletionEvent>) {
        let _ = self.stream.set(runtime.llm().bridge().stream_sink());
        let _ = self.completions.set(completions);
        *self.runtime() = Some(runtime);
    }

    fn fail_setup(&self, error: String) {
        *self
            .setup_error
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(error);
    }
}

pub fn start(app: &AppHandle) {
    models::spawn_setup(app.clone());
    ticker::spawn(app.clone());
    ops_pages::purge_on_start(app);
}
