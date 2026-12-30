use std::mem;

use serde_json::json;

use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::ui_text::{self, CHAT_ECHO_LOG};

const STEERING_PREFIX: &str = "[Message from the user while you were working. Apply it from your next step on. It adds to the current task unless the user clearly asks to change or stop it.]\n";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn steer(&mut self, text: &str) -> bool {
        let text = text.trim();
        if !self.state.running || text.is_empty() {
            return false;
        }
        self.ui
            .log(&ui_text::render(CHAT_ECHO_LOG, &[("text", text)]));
        self.state.steering.push(text.to_string());
        true
    }

    pub(super) fn apply_steering(&mut self) {
        for text in mem::take(&mut self.state.steering) {
            self.state.messages.push(json!({
                "role": "user",
                "content": format!("{STEERING_PREFIX}{text}"),
            }));
        }
    }
}
