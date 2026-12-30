use std::time::Instant;

use serde_json::Value;

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::ui_text::{DENIAL_LIMIT_LOG, REPEAT_DENIED_LOG};

pub const DENIAL_LIMIT: usize = 3;

pub(super) fn action_key(action: &Value) -> String {
    action.to_string()
}

fn repeat_observation(name: &str) -> String {
    format!(
        "The user already declined this exact action ({name}) in this run, so it was not run again. Do not retry it; finish with what you have or explain the blocker."
    )
}

fn denial_limit_observation(name: &str) -> String {
    format!(
        "Not run: the user has already declined {DENIAL_LIMIT} actions in this run, so {name} was not offered for approval. Stop trying actions that need permission. Finish now: tell the user what was done, what is blocked, and what they can allow to continue."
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

    pub(super) fn refuses_after_denials(&mut self, name: &str, now: Instant) -> bool {
        if self.state.denied_actions.len() < DENIAL_LIMIT {
            return false;
        }
        self.ui.log(DENIAL_LIMIT_LOG);
        let observation = denial_limit_observation(name);
        self.apply_outcome(ActionOutcome::Continue { observation }, now);
        true
    }
}
