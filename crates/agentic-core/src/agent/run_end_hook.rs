use std::thread;

use super::hook_gate::SkipUnapproved;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use super::safeguards::HookSetup;
use crate::shell_hooks::{RunEndCall, RunStepSummary};
use crate::ui_text::WAITING_REPLY_STATUS;

fn run_end_hooks(setup: &HookSetup, call: RunEndCall<'_>) {
    let hooks = &setup.hooks;
    thread::scope(|scope| {
        scope.spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build();
            if let Ok(runtime) = runtime {
                runtime.block_on(hooks.run_end(call, &SkipUnapproved));
            }
        });
    });
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn run_end_shell_hooks(&self, status: &str) {
        let Some(setup) = self.safeguards.hooks.clone() else {
            return;
        };
        if status == WAITING_REPLY_STATUS || !setup.hooks.has_run_end_hook() {
            return;
        }
        let steps: Vec<RunStepSummary> = self
            .state
            .run_steps
            .iter()
            .map(|step| RunStepSummary {
                tool: step.tool.clone(),
                line: step.line.clone(),
            })
            .collect();
        let session = self.session_id();
        let call = RunEndCall {
            status,
            final_answer: self.state.final_answer.as_deref(),
            steps: &steps,
            session_id: &session,
            cwd: &setup.cwd,
        };
        run_end_hooks(&setup, call);
    }
}
