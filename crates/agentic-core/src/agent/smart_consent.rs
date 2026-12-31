use std::sync::Arc;

use serde_json::Value;

use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::approval::{
    ApprovalJudge, ConsentRequest, GateDecision, is_sensitive_host, smart_decision,
};
use crate::cli_agents::ASK_CLI_AGENT_TOOL;
use crate::external::opencli_args;
use crate::ui_text::{self, SMART_APPROVED_LOG};

const CODE_TOOLS: [&str; 5] = [
    "execute_python",
    "execute_rust",
    "run_code",
    "run_script",
    "shell_start",
];
const PROMPT_KEY: &str = "prompt";
const OPENCLI: &str = "opencli";
const CODE_KEY: &str = "code";
const ARG_SEPARATOR: &str = " ";
const FLAGGED_PREFIX: &str = "tool ";

#[derive(Clone)]
pub struct SmartApproval {
    pub judge: Arc<dyn ApprovalJudge>,
    pub operator_policy: String,
}

pub(super) fn command_text(name: &str, action: &Value) -> Option<String> {
    if CODE_TOOLS.contains(&name) {
        return action[CODE_KEY].as_str().map(str::to_string);
    }
    if name == ASK_CLI_AGENT_TOOL {
        return action[PROMPT_KEY].as_str().map(str::to_string);
    }
    (name == OPENCLI).then(|| opencli_args(action).join(ARG_SEPARATOR))
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn with_smart_approval(mut self, smart: SmartApproval) -> Self {
        self.smart = Some(smart);
        self
    }

    pub(super) fn smart_allows(
        &self,
        name: &str,
        action: &Value,
        request: &ConsentRequest,
    ) -> bool {
        let Some(smart) = &self.smart else {
            return false;
        };
        if is_sensitive_host(&request.host) {
            return false;
        }
        let Some(command) = command_text(name, action) else {
            return false;
        };
        let description = format!("{FLAGGED_PREFIX}{}", request.tool);
        let decision = smart_decision(
            smart.judge.as_ref(),
            request.risk,
            &command,
            &description,
            &smart.operator_policy,
        );
        if decision != GateDecision::Allow {
            return false;
        }
        self.ui.log(&ui_text::render(
            SMART_APPROVED_LOG,
            &[("tool", &request.tool)],
        ));
        true
    }
}
