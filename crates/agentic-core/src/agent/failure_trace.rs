use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::guard::looks_failed;

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn trace_outcome(
        &mut self,
        name: &str,
        outcome: &ActionOutcome,
        traces_before: usize,
    ) {
        if self.state.failed_tool_traces.len() != traces_before {
            return;
        }
        match outcome {
            ActionOutcome::Continue { observation } | ActionOutcome::Wait { observation, .. } => {
                self.trace_observation(name, observation);
            }
            ActionOutcome::Async => self.state.async_tool = Some(name.to_string()),
            _ => {}
        }
    }

    pub(super) fn trace_async_observation(&mut self, observation: &str) {
        if let Some(name) = self.state.async_tool.take() {
            self.trace_observation(&name, observation);
        }
    }

    fn trace_observation(&mut self, name: &str, observation: &str) {
        if looks_failed(observation) {
            self.note_tool_failure(name, observation);
            return;
        }
        let failed_before = self
            .state
            .failed_tool_traces
            .iter()
            .any(|(failed, _)| failed == name);
        if failed_before {
            self.note_tool_success(name);
        }
    }
}
