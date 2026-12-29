use std::time::Instant;

use agentic_core::agent::RunOrigin;
use agentic_core::gateway::service::{AgentDriver, GateRequest, RunStatus, Submission};
use agentic_core::settings::{load_settings, preferred_model_labels};
use tauri::{AppHandle, Manager};

use super::hydrate::send_hydrate;
use super::ops_runtime::{sync_running, with_runtime};
use super::panel_ui::emit_log;
use super::{AgentHost, HostRuntime};
use crate::state::AppState;

const NO_EXTRA_CONTEXT: &str = "";
const PROMPT_LOG_PREFIX: &str = "Telegram: ";

pub struct HostDriver {
    app: AppHandle,
}

impl HostDriver {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }

    fn refresh(&self) {
        sync_running(&self.app);
        send_hydrate(&self.app);
    }

    fn start_run(&self, runtime: &mut HostRuntime, text: &str) -> Submission {
        let settings = load_settings(&self.app.state::<AppState>().paths);
        runtime.apply_settings(&settings);
        runtime
            .llm()
            .bridge()
            .set_preferred_models(preferred_model_labels(&settings));
        self.app.state::<AppState>().guards().clear();
        emit_log(&self.app, &format!("{PROMPT_LOG_PREFIX}{text}"));
        runtime.start_as(RunOrigin::Gateway, NO_EXTRA_CONTEXT, text, Instant::now());
        if runtime.state.running {
            Submission::Accepted
        } else {
            Submission::Rejected
        }
    }
}

fn is_gateway_run(runtime: &HostRuntime) -> bool {
    runtime.state.origin == RunOrigin::Gateway
}

fn answer_question(runtime: &mut HostRuntime, text: &str) -> Submission {
    if !is_gateway_run(runtime) || runtime.state.pending_approval.is_some() {
        return Submission::Rejected;
    }
    runtime.chat(NO_EXTRA_CONTEXT, text, Instant::now());
    Submission::Accepted
}

impl AgentDriver for HostDriver {
    fn submit(&self, text: &str) -> Submission {
        let host = self.app.state::<AgentHost>();
        let mut guard = host.runtime();
        let outcome = match guard.as_mut() {
            None => Submission::Rejected,
            Some(runtime) if runtime.awaits_reply() => answer_question(runtime, text),
            Some(runtime) if runtime.state.running => Submission::Rejected,
            Some(runtime) => self.start_run(runtime, text),
        };
        drop(guard);
        self.refresh();
        outcome
    }

    fn status(&self) -> RunStatus {
        let host = self.app.state::<AgentHost>();
        let guard = host.runtime();
        let Some(runtime) = guard.as_ref().filter(|runtime| is_gateway_run(runtime)) else {
            return RunStatus::Idle;
        };
        let state = &runtime.state;
        if let Some(pending) = &state.pending_approval {
            return RunStatus::Approval(GateRequest::from_pending(pending));
        }
        if let Some(question) = &state.question {
            return RunStatus::Question(question.text.clone());
        }
        if state.running {
            return RunStatus::Working;
        }
        RunStatus::Idle
    }

    fn take_answer(&self) -> Option<String> {
        let host = self.app.state::<AgentHost>();
        let mut guard = host.runtime();
        let runtime = guard
            .as_mut()
            .filter(|runtime| is_gateway_run(runtime) && !runtime.state.running)?;
        runtime.state.final_answer.take()
    }

    fn allow(&self) {
        with_runtime(&self.app, |runtime| {
            runtime.allow_pending(false, Instant::now());
        });
        self.refresh();
    }

    fn deny(&self) {
        with_runtime(&self.app, |runtime| runtime.deny_pending(Instant::now()));
        self.refresh();
    }
}
