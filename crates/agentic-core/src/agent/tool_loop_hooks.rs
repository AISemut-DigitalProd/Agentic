use std::time::Instant;

use serde_json::Value;

use super::observation::push_observation;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::guard::{ToolCallSignature, ToolLoopVerdict};
use crate::tools::changes_page_state;
pub use crate::ui_text::TOOL_LOOP_HALT_STATUS;
use crate::ui_text::{TOOL_LOOP_BLOCK_LOG, TOOL_LOOP_HALT_LOG};

pub const MAX_FAILED_ACTIONS: usize = 8;
const NO_REF: &str = "no-ref";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn tool_loop_allows(&mut self, name: &str, action: &Value, now: Instant) -> bool {
        let signature = ToolCallSignature::from_call(name, action);
        let hard_stop = self.state.origin.is_unattended();
        if let Some(message) = self.llm.reject_mark(action) {
            self.ui.log(&message);
            push_observation(&mut self.state, message);
            self.state.pending_at = Some(now);
            return false;
        }
        self.state
            .tool_loop
            .observe_screen(&self.llm.screen_change());
        if let ToolLoopVerdict::Block(notice) =
            self.state.tool_loop.before_call(&signature, hard_stop)
        {
            self.ui.log(TOOL_LOOP_BLOCK_LOG);
            self.remember_failed_action(name, action);
            push_observation(&mut self.state, notice.synthetic_result());
            self.state.pending_at = Some(now);
            return false;
        }
        let page_marker = if changes_page_state(name) {
            self.llm.page_fingerprint()
        } else {
            String::new()
        };
        self.state.tool_loop.begin_call(signature, page_marker);
        true
    }

    pub(super) fn enforce_tool_loop_halt(&mut self) -> bool {
        if self.state.tool_loop.take_halt().is_none() {
            return false;
        }
        self.ui.log(TOOL_LOOP_HALT_LOG);
        self.settle_skills(false);
        self.pause_run(TOOL_LOOP_HALT_STATUS);
        true
    }

    fn remember_failed_action(&mut self, name: &str, action: &Value) {
        let target = action["ref"]
            .as_str()
            .or_else(|| action["selector"].as_str())
            .unwrap_or(NO_REF);
        let signature = format!("{name}({target})");
        let failed = &mut self.state.failed_actions;
        if failed.contains(&signature) {
            return;
        }
        if failed.len() >= MAX_FAILED_ACTIONS {
            failed.remove(0);
        }
        failed.push(signature);
    }
}
