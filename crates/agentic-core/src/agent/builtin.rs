use std::time::Instant;

use serde_json::Value;

use super::completion::ActionOutcome;
use super::evidence::recall_observation;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::tools::ACTION_KEY;

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn try_builtin(&mut self, action: &Value, _now: Instant) -> Option<ActionOutcome> {
        match action[ACTION_KEY].as_str().unwrap_or_default() {
            "recall_observation" => Some(self.recall(action)),
            _ => None,
        }
    }

    fn recall(&mut self, action: &Value) -> ActionOutcome {
        let id = action["id"].as_str().unwrap_or_default();
        self.ui.log(&format!("🔍 recall {id}"));
        ActionOutcome::Continue {
            observation: recall_observation(&self.state.obs_store, id),
        }
    }
}
