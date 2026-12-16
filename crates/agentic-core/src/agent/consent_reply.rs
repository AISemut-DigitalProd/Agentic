use std::time::Instant;

use serde_json::json;

use super::observation::push_observation;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::{AgentRuntime, RUNNING_STATUS};
use super::status::set_status;
use crate::approval::can_remember;
use crate::tools::ACTION_KEY;

pub const APPROVAL_EXPIRED_LOG: &str = "Approval expired because the target tab or site changed.";
pub const DENIED_LOG: &str = "✕ Action denied by user.";
const STOPPED_STATUS: &str = "Stopped";
const GRANTED_LOG: &str = "✔ Permission granted for this action.";
const SAVE_FAILED_LOG: &str = "Could not save permission. Retry or choose Allow once.";
const RUN_ALWAYS_LOG: &str = "✔ Always allowed for this agent run. Stop the run to reset; use Settings → AI for persistent auto-allow.";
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
        if pending.is_view_bound()
            && (pending.view.is_none() || pending.view != self.executor.page_view())
        {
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
            self.ui.log(&format!(
                "✔ Always allowed {} on {}. Change it in Permissions & Audit.",
                request.tool, request.host
            ));
        } else if always {
            self.state.grants.allow_all = true;
            self.ui.log(RUN_ALWAYS_LOG);
        } else {
            self.ui.log(GRANTED_LOG);
        }
        self.state.grants.allow_once = Some((request.tool, request.host));
        self.state.running = true;
        set_status(&mut self.state, &self.ui, RUNNING_STATUS);
        self.execute_action(&pending.action, now);
        self.state.grants.allow_once = None;
    }

    pub fn deny_pending(&mut self, now: Instant) {
        let Some(pending) = self.state.pending_approval.take() else {
            self.state.running = false;
            set_status(&mut self.state, &self.ui, STOPPED_STATUS);
            return;
        };
        let name = pending.action[ACTION_KEY].as_str().unwrap_or_default();
        self.ui.log(DENIED_LOG);
        let (result, skipped) = match name {
            "mcp" => (MCP_DECLINED.to_string(), MCP_SKIPPED),
            "execute_rust" => (
                json!({"status": "denied", "stderr": RUST_DECLINED}).to_string(),
                OTHER_SKIPPED,
            ),
            _ => (
                format!(
                    "User declined this action ({name}). Do not repeat it; continue with another approach or explain the blocker."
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
