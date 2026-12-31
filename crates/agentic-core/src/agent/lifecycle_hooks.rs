use std::thread;

use super::hook_gate::SkipUnapproved;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use super::safeguards::HookSetup;
use crate::safety::redact_secrets;
use crate::shell_hooks::{HookEvent, HookOutcome, LifecycleCall};
use crate::ui_text::{self, HOOK_SESSION_LOG, HOOK_STOP_LOG};

pub const MAX_STOP_RETRIES: u32 = 2;
const CONTEXT_GAP: &str = "\n\n";

fn run_lifecycle_hook(setup: &HookSetup, call: LifecycleCall<'_>) -> HookOutcome {
    let hooks = &setup.hooks;
    thread::scope(|scope| {
        scope
            .spawn(move || {
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build();
                match runtime {
                    Ok(runtime) => runtime.block_on(hooks.run_lifecycle(call, &SkipUnapproved)),
                    Err(_) => HookOutcome::Proceed,
                }
            })
            .join()
            .unwrap_or(HookOutcome::Proceed)
    })
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn apply_session_start_hooks(&mut self) {
        let Some(setup) = self.safeguards.hooks.clone() else {
            return;
        };
        if !setup.hooks.has_lifecycle_hook(HookEvent::SessionStart) {
            return;
        }
        let session = self.session_id();
        let call = LifecycleCall {
            event: HookEvent::SessionStart,
            task: &self.state.task,
            final_answer: None,
            stop_attempt: 0,
            session_id: &session,
            cwd: &setup.cwd,
        };
        let HookOutcome::Context(text) = run_lifecycle_hook(&setup, call) else {
            return;
        };
        let context = &mut self.state.extra_system_context;
        if !context.is_empty() {
            context.push_str(CONTEXT_GAP);
        }
        context.push_str(&redact_secrets(&text));
        self.ui.log(HOOK_SESSION_LOG);
    }

    pub(super) fn stop_hook_reason(&mut self, answer: &str) -> Option<String> {
        let setup = self.safeguards.hooks.clone()?;
        let retries = self.state.stop_hook_retries;
        if retries >= MAX_STOP_RETRIES || !setup.hooks.has_lifecycle_hook(HookEvent::Stop) {
            return None;
        }
        let session = self.session_id();
        let call = LifecycleCall {
            event: HookEvent::Stop,
            task: &self.state.task,
            final_answer: Some(answer),
            stop_attempt: retries,
            session_id: &session,
            cwd: &setup.cwd,
        };
        let HookOutcome::Block(message) = run_lifecycle_hook(&setup, call) else {
            return None;
        };
        self.state.stop_hook_retries += 1;
        self.ui
            .log(&ui_text::render(HOOK_STOP_LOG, &[("message", &message)]));
        Some(message)
    }
}
