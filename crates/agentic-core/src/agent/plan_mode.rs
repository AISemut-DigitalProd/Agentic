use std::time::Instant;

use serde_json::Value;

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::approval::{Risk, consent_spec};
use crate::tools::{is_read_only, tool_name};

pub const PLAN_MODE_NOTE: &str = "PLAN MODE is active: this run is read-only. Investigate with read-only tools only, change nothing, run nothing, and do not ask for permission. End the run with done, whose summary is the full written plan: goal, the files or sources you checked, numbered concrete steps, risks and open questions.";
const PLAN_MODE_REFUSAL: &str = "Plan mode is read-only: this action was not run. Use only read-only tools to investigate, then finish with done and a written plan.";
const CONTROL_TOOLS: [&str; 6] = [
    "done",
    "ask_user",
    "need_continuation",
    "memory",
    "tool_search",
    "schedule",
];

pub fn plan_mode_allows(name: &str, action: &Value) -> bool {
    let reads = consent_spec(name, action).is_none_or(|spec| spec.risk == Risk::Read);
    reads && (is_read_only(name) || CONTROL_TOOLS.contains(&name))
}

pub fn plan_mode_tools(tools: &[Value]) -> Vec<Value> {
    tools
        .iter()
        .filter(|tool| {
            let name = tool_name(tool);
            is_read_only(name) || CONTROL_TOOLS.contains(&name)
        })
        .cloned()
        .collect()
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn set_plan_mode(&mut self, enabled: bool) {
        self.state.plan_mode = enabled;
        if self.state.running {
            self.refresh_system_prompt();
        }
    }

    pub(super) fn plan_mode_refuses(&mut self, name: &str, action: &Value, now: Instant) -> bool {
        if !self.state.plan_mode || plan_mode_allows(name, action) {
            return false;
        }
        self.apply_outcome(
            ActionOutcome::Continue {
                observation: PLAN_MODE_REFUSAL.to_string(),
            },
            now,
        );
        true
    }
}
