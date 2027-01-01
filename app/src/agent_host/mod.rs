mod actions;
mod automation_setup;
mod bookmark_errors;
mod cli_models;
mod delegate_setup;
mod documents_setup;
mod executor;
mod gateway_driver;
mod gateway_setup;
pub mod gateway_state;
mod harness_setup;
mod hydrate;
mod integrations_setup;
mod llm_services;
pub(crate) mod local_clock;
pub mod mentions;
mod models;
mod narration;
pub mod ops;
mod ops_accounts;
pub(crate) mod ops_bookmarks;
mod ops_cli_agents;
mod ops_doctor;
mod ops_egress;
mod ops_estop;
pub mod ops_extras;
mod ops_gateway;
mod ops_goals;
mod ops_llm;
mod ops_llm_catalog;
mod ops_llm_saving;
mod ops_mcp;
mod ops_mcp_import;
mod ops_memory;
mod ops_pages;
mod ops_pages_approvals;
mod ops_pages_history;
mod ops_pages_memory;
mod ops_pages_runs;
mod ops_pages_settings;
mod ops_pages_usage;
mod ops_panel;
pub(crate) mod ops_parental;
mod ops_profiles;
mod ops_recorder;
mod ops_replay;
mod ops_rollback;
mod ops_runtime;
mod ops_schedules;
mod ops_site_notes;
mod ops_skills;
mod ops_trajectory;
mod ops_update;
mod ops_user_profile;
mod ops_voice;
mod ops_watch;
mod page_events;
pub(crate) mod panel_ui;
mod parental_tick;
mod primary_key;
mod profile_session;
mod refs_flow;
pub mod replay_setup;
mod runtime_extras;
mod runtime_services;
mod session;
mod setup;
mod shadow_setup;
mod side_questions;
mod smart_setup;
mod stop_request;
mod thread_ops;
mod ticker;
pub(crate) mod title_flow;
mod voice;
mod watch_errors;
mod watch_setup;

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Mutex, MutexGuard, PoisonError};

use agentic_core::agent::{AgentRuntime, CompletionEvent, PageAwareLlm, StreamSink};
use llm_services::LlmServices;
use serde_json::Value;
use session::PanelSession;
use side_questions::SideQuestions;
use tauri::AppHandle;

pub use actions::{NAVIGATE_SETTLE, action_wait, is_failed_snippet};
pub use agentic_core::approval::is_web_url;
pub use executor::PageExecutor;
pub use panel_ui::PanelUi;
pub use voice::VoiceInput;

pub type HostRuntime = AgentRuntime<PageExecutor, PageAwareLlm, PanelUi>;

#[derive(Default)]
pub struct AgentHost {
    runtime: Mutex<Option<HostRuntime>>,
    setup_error: Mutex<Option<String>>,
    stream: Mutex<Option<StreamSink>>,
    completions: Mutex<Option<Sender<CompletionEvent>>>,
    setup_generation: AtomicU64,
    last_hydrate: Mutex<Value>,
    session: Mutex<PanelSession>,
    side_questions: SideQuestions,
    llm_services: LlmServices,
    stop_request: stop_request::StopRequest,
}

impl AgentHost {
    pub fn runtime(&self) -> MutexGuard<'_, Option<HostRuntime>> {
        lock(&self.runtime)
    }

    pub fn setup_error(&self) -> Option<String> {
        lock(&self.setup_error).clone()
    }

    pub fn session(&self) -> MutexGuard<'_, PanelSession> {
        lock(&self.session)
    }

    fn side_questions(&self) -> &SideQuestions {
        &self.side_questions
    }

    pub fn llm_services(&self) -> &LlmServices {
        &self.llm_services
    }

    pub fn completions(&self) -> Option<Sender<CompletionEvent>> {
        lock(&self.completions).clone()
    }

    fn stream_sink(&self) -> Option<StreamSink> {
        lock(&self.stream).clone()
    }

    fn begin_setup(&self) -> u64 {
        *lock(&self.setup_error) = None;
        self.setup_generation.fetch_add(1, Ordering::SeqCst) + 1
    }

    fn is_current_setup(&self, generation: u64) -> bool {
        self.setup_generation.load(Ordering::SeqCst) == generation
    }

    fn install(&self, generation: u64, prepared: PreparedRuntime) -> InstallOutcome {
        if !self.is_current_setup(generation) {
            return InstallOutcome::Superseded;
        }
        let mut guard = self.runtime();
        if guard.as_ref().is_some_and(|old| old.state.running) {
            return InstallOutcome::Busy(Box::new(prepared));
        }
        let PreparedRuntime {
            mut runtime,
            completions,
        } = prepared;
        if let Some(old) = guard.take() {
            runtime.restore_conversation(old.thread_messages(), old.outputs().to_vec());
            runtime.restore_todos(old.thread_todos());
        }
        *lock(&self.stream) = Some(runtime.llm().bridge().stream_sink());
        *lock(&self.completions) = Some(completions);
        *lock(&self.setup_error) = None;
        *guard = Some(runtime);
        InstallOutcome::Installed
    }

    fn fail_setup(&self, generation: u64, error: String) {
        if self.is_current_setup(generation) {
            *lock(&self.setup_error) = Some(error);
        }
    }
}

struct PreparedRuntime {
    runtime: HostRuntime,
    completions: Sender<CompletionEvent>,
}

enum InstallOutcome {
    Installed,
    Busy(Box<PreparedRuntime>),
    Superseded,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn start(app: &AppHandle) {
    setup::spawn_setup(app.clone());
    ticker::spawn(app.clone());
    ops_pages::purge_on_start(app);
}
