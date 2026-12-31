use std::time::Instant;

use super::completion::ActionOutcome;
use super::observation::push_observation;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::ui_text::{self, DISPATCH_DONE_LOG, DONE_STATUS};

fn stop_blocked_observation(reason: &str) -> String {
    format!(
        "A shell hook refused to let you finish yet: {reason}. Address this, then give your final answer again."
    )
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn complete_run(&mut self, summary: String, now: Instant) {
        if let Some(reason) = self.stop_hook_reason(&summary) {
            let observation = stop_blocked_observation(&reason);
            self.apply_outcome(ActionOutcome::Continue { observation }, now);
            return;
        }
        self.settle_skills(true);
        self.reflect_on_done();
        if self.state.active_tool_call_id.is_some() {
            push_observation(&mut self.state, format!("ok: done {summary}"));
        }
        self.state.final_answer = Some(summary.clone());
        self.finish_run(DONE_STATUS);
        self.ui.log(&ui_text::render(
            DISPATCH_DONE_LOG,
            &[("summary", &summary)],
        ));
    }
}
