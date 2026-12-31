use std::time::Instant;

use serde_json::Value;

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use super::smart_consent::command_text;
use crate::approval::RuleEffect;

pub(super) fn rule_subject(name: &str, action: &Value) -> String {
    command_text(name, action).unwrap_or_else(|| action.to_string())
}

fn denied_observation(name: &str) -> String {
    format!(
        "Not run: a permission rule set by the user denies this {name} action. Do not retry it or work around it with another tool; finish with what you have or explain the blocker."
    )
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn rule_effect(&self, name: &str, action: &Value) -> Option<RuleEffect> {
        self.approvals
            .rules
            .effect(name, &rule_subject(name, action))
    }

    pub(super) fn blocked_by_rule(&mut self, name: &str, action: &Value, now: Instant) -> bool {
        if self.rule_effect(name, action) != Some(RuleEffect::Deny) {
            return false;
        }
        let observation = denied_observation(name);
        self.apply_outcome(ActionOutcome::Continue { observation }, now);
        true
    }
}
