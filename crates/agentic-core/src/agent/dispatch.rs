use std::time::Instant;

use serde_json::Value;

use super::completion::ActionOutcome;
use super::observation::push_observation;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use super::status::set_status;
use crate::tools::{ACTION_KEY, changes_page_state, tool_call_to_action};

const DONE_STATUS: &str = "Done";
const WAITING_STATUS: &str = "Waiting for user";
const STOPPED_STATUS: &str = "Stopped";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn dispatch_next(&mut self, now: Instant) {
        let Some(call) = self.state.tool_queue.pop_front() else {
            self.advance();
            return;
        };
        let action = tool_call_to_action(&call.name, &call.arguments);
        self.state.active_tool_call_id = Some(call.id);
        self.execute_action(&action, now);
    }

    pub(super) fn execute_action(&mut self, action: &Value, now: Instant) {
        if changes_page_state(action[ACTION_KEY].as_str().unwrap_or_default()) {
            self.state.state_changed = true;
        }
        let outcome = match self.try_builtin(action, now) {
            Some(outcome) => outcome,
            None => self.executor.execute(action),
        };
        self.apply_outcome(outcome, now);
    }

    fn apply_outcome(&mut self, outcome: ActionOutcome, now: Instant) {
        match outcome {
            ActionOutcome::Continue { observation } => {
                push_observation(&mut self.state, observation);
                self.state.pending_at = Some(now);
            }
            ActionOutcome::Wait { observation, delay } => {
                push_observation(&mut self.state, observation);
                self.state.pending_at = Some(now + delay);
            }
            ActionOutcome::Async => self.state.awaiting_completion = true,
            ActionOutcome::Done { summary } => {
                self.finish_run(DONE_STATUS);
                self.ui.log(&format!("✅ {summary}"));
            }
            ActionOutcome::AskUser { question } => {
                self.ui.log(&format!("❓ {question}"));
                self.state.question = Some(question);
                self.finish_run(WAITING_STATUS);
            }
            ActionOutcome::Stop { reason } => {
                self.finish_run(STOPPED_STATUS);
                self.ui.log(&format!("⏹ {reason}"));
            }
        }
    }

    fn finish_run(&mut self, status: &str) {
        self.state.running = false;
        self.state.pending_at = None;
        set_status(&mut self.state, &self.ui, status);
    }
}
