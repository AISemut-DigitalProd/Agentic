use std::time::Instant;

use serde_json::Value;

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::llm::INVALID_ARGUMENTS_KEY;
use crate::ui_text::{self, MALFORMED_ARGUMENTS_LOG};

const MALFORMED_OBSERVATION: &str = "Your tool call arguments were not valid JSON, so nothing ran. Send the call again with one complete JSON object. Parser error: ";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn reject_malformed(&mut self, action: &Value, now: Instant) -> bool {
        let Some(error) = action[INVALID_ARGUMENTS_KEY].as_str() else {
            return false;
        };
        self.ui.log(&ui_text::render(
            MALFORMED_ARGUMENTS_LOG,
            &[("error", error)],
        ));
        let observation = format!("{MALFORMED_OBSERVATION}{error}");
        self.apply_outcome(ActionOutcome::Continue { observation }, now);
        true
    }
}
