use std::time::Instant;

use serde_json::json;

use super::observation::push_observation;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::{AgentRuntime, RUNNING_STATUS};
use super::status::set_status;
use crate::approval::{Risk, can_remember};
use crate::tools::ACTION_KEY;
use crate::ui_text::{
    self, ALWAYS_ALLOWED_LOG, GRANTED_LOG, RUN_ALWAYS_LOG, RUN_ALWAYS_TOOL_LOG, SAVE_FAILED_LOG,
    STOPPED_STATUS,
};
pub use crate::ui_text::{APPROVAL_EXPIRED_LOG, DENIED_LOG};
const MCP_DECLINED: &str = "User declined this MCP call. Do not repeat it. Continue with other available evidence or explain what is blocked.";
const MCP_SKIPPED: &str =
    "Skipped after the user declined an MCP call. Reconsider whether this action is still needed.";
const OTHER_SKIPPED: &str =
    "Skipped after another call was declined. Continue with the remaining plan.";
const RUST_DECLINED: &str = "User declined the Rust helper.";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn allow_pending(&mut self, always: bool, now: Instant) {
        let Some(pending) = self.state.pending_approval.take() else {
            return;
        };
        if pending.is_view_bound() && pending.view != self.executor.page_view() {
            self.ui.log(APPROVAL_EXPIRED_LOG);
            set_status(&mut self.state, &self.ui, STOPPED_STATUS);
            return;
        }
        let request = pending.request.clone();
        if always && can_remember(request.risk, &request.tool, &request.host) {
            if self
                .approvals
                .store
                .remember(&request.tool, &request.host, true)
                .is_err()
            {
                self.state.pending_approval = Some(pending);
                self.ui.log(SAVE_FAILED_LOG);
                return;
            }
            self.ui.log(&ui_text::render(
                ALWAYS_ALLOWED_LOG,
                &[("tool", &request.tool), ("host", &request.host)],
            ));
        } else if always && request.risk == Risk::External {
            self.state.grants.allow_tools.insert(request.tool.clone());
            self.ui.log(&ui_text::render(
                RUN_ALWAYS_TOOL_LOG,
                &[("tool", &request.tool)],
            ));
        } else if always {
            self.state.grants.allow_all = true;
            self.ui.log(RUN_ALWAYS_LOG);
        } else {
            self.ui.log(GRANTED_LOG);
        }
        if self.answer_script_approval(true) {
            return;
        }
        self.state.grants.allow_once = Some((request.tool, request.host));
        self.state.running = true;
        set_status(&mut self.state, &self.ui, RUNNING_STATUS);
        self.execute_action(&pending.action, now);
        self.state.grants.allow_once = None;
    }

    pub fn deny_pending(&mut self, now: Instant) {
        if self.deny_script_approval() {
            return;
        }
        let Some(pending) = self.state.pending_approval.take() else {
            self.state.running = false;
            set_status(&mut self.state, &self.ui, STOPPED_STATUS);
            return;
        };
        let name = pending.action[ACTION_KEY].as_str().unwrap_or_default();
        self.ui.log(DENIED_LOG);
        self.remember_denial(&pending.action);
        let (result, skipped) = match name {
            "mcp" => (MCP_DECLINED.to_string(), MCP_SKIPPED),
            "execute_rust" => (
                json!({"status": "denied", "stderr": RUST_DECLINED}).to_string(),
                OTHER_SKIPPED,
            ),
            _ => (
                format!(
                    "User declined this action ({name}), so it did not run. Do not retry it and do not use a different tool to get the same result. Continue only with steps that do not need it; if the task cannot go on without it, stop and tell the user what is blocked."
                ),
                OTHER_SKIPPED,
            ),
        };
        push_observation(&mut self.state, result);
        while let Some(call) = self.state.tool_queue.pop_front() {
            self.state.messages.push(json!({
                "role": "tool", "tool_call_id": call.id, "content": skipped
            }));
        }
        self.state.running = true;
        self.state.pending_at = Some(now);
        set_status(&mut self.state, &self.ui, RUNNING_STATUS);
    }
}
