use serde_json::{Value, json};

use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::approval::refuse_credential_entry;
use crate::tool_registry::{Admission, ToolRegistry, mcp_server_label};

const MCP_CALL: &str = "mcp";
const SERVER_KEY: &str = "server";
const TOOL_KEY: &str = "tool";
const ARGUMENTS_KEY: &str = "arguments";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn audit_ungated(&self, name: &str, admission: &Admission) {
        if let Admission::Ready {
            risk,
            consent: None,
        } = admission
        {
            ToolRegistry::builtin().audit_success(&self.approvals, name, *risk);
        }
    }

    pub(super) fn admit_script_action(&self, name: &str, action: &Value) -> Result<(), String> {
        let admission = ToolRegistry::builtin().admit(name, action);
        if let Admission::Rejected(rejection) = admission {
            ToolRegistry::builtin().audit_rejection(&self.approvals, &rejection);
            return Err(rejection.message);
        }
        if let Some(refusal) = refuse_credential_entry(name, action) {
            return Err(refusal.to_string());
        }
        if let Some(refusal) = self.parental_refusal(name, action) {
            return Err(refusal);
        }
        if let Some(refusal) = self.pre_hook_refusal(name, action) {
            return Err(refusal);
        }
        self.audit_ungated(name, &admission);
        Ok(())
    }

    pub(super) fn reject_live_mcp_action(&self, name: &str, action: &Value) -> Option<String> {
        if name != MCP_CALL {
            return None;
        }
        let label = mcp_server_label(
            action[SERVER_KEY].as_str().unwrap_or_default().trim(),
            action[TOOL_KEY].as_str().unwrap_or_default().trim(),
        );
        let arguments = action.get(ARGUMENTS_KEY).cloned().unwrap_or(json!({}));
        let Admission::Rejected(rejection) = self.live_tools.admit(&label, &arguments) else {
            return None;
        };
        self.live_tools.audit_rejection(&self.approvals, &rejection);
        Some(rejection.message)
    }
}
