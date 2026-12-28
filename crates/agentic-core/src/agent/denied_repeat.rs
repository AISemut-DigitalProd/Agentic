use std::time::Instant;

use serde_json::Value;

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::ui_text::REPEAT_DENIED_LOG;

pub(super) fn action_key(action: &Value) -> String {
    action.to_string()
}

fn repeat_observation(name: &str) -> String {
    format!(
        "The user already declined this exact action ({name}) in this run, so it was not run again. Do not retry it; finish with what you have or explain the blocker."
    )
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn remember_denial(&mut self, action: &Value) {
        self.state.denied_actions.insert(action_key(action));
    }

    pub(super) fn refuses_repeated_denial(
        &mut self,
        name: &str,
        action: &Value,
        now: Instant,
    ) -> bool {
        if !self.state.denied_actions.contains(&action_key(action)) {
            return false;
        }
        self.ui.log(REPEAT_DENIED_LOG);
        let observation = repeat_observation(name);
        self.apply_outcome(ActionOutcome::Continue { observation }, now);
        true
    }
}
