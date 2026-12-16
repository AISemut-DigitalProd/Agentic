mod actions;
mod executor;
mod hydrate;
pub mod mentions;
mod models;
pub mod ops;
mod page_events;
pub(crate) mod panel_ui;
mod ticker;

use std::sync::mpsc::Sender;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

use agentic_core::agent::{AgentRuntime, CompletionEvent, PageAwareLlm, StreamSink};
use serde_json::Value;
use tauri::AppHandle;

pub use actions::{NAVIGATE_SETTLE, action_wait, is_failed_snippet};
pub use agentic_core::approval::is_web_url;
pub use executor::PageExecutor;
pub use panel_ui::PanelUi;

pub const BOOTSTRAP_SYSTEM_PROMPT: &str = "You are the AISemut_Agentic agent: you drive the AISemut_Agentic browser for the user and act only through the tools you are given.";

pub type HostRuntime = AgentRuntime<PageExecutor, PageAwareLlm, PanelUi>;

#[derive(Default)]
pub struct AgentHost {
    runtime: Mutex<Option<HostRuntime>>,
    setup_error: Mutex<Option<String>>,
    stream: OnceLock<StreamSink>,
    completions: OnceLock<Sender<CompletionEvent>>,
    last_hydrate: Mutex<Value>,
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
}
