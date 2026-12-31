use std::collections::HashMap;
use std::time::Instant;

use serde_json::Value;

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::guard::ToolCallSignature;
use crate::ui_text::{REPEAT_CALL_LOG, SEARCH_BUDGET_LOG};

pub const IDENTICAL_CALL_LIMIT: u32 = 3;
pub const WEB_SEARCH_LIMIT: u32 = 8;
const WEB_SEARCH_TOOL: &str = "web_search";

#[derive(Debug, Default)]
pub struct CallCounts {
    identical: HashMap<ToolCallSignature, u32>,
    per_tool: HashMap<String, u32>,
}

pub enum CallRefusal {
    Identical,
    SearchBudget,
}

impl CallCounts {
    pub fn record(&mut self, name: &str, action: &Value) -> Option<CallRefusal> {
        let identical = self
            .identical
            .entry(ToolCallSignature::from_call(name, action))
            .or_default();
        *identical += 1;
        let identical = *identical;
        let total = self.per_tool.entry(name.to_string()).or_default();
        *total += 1;
        if identical >= IDENTICAL_CALL_LIMIT {
            return Some(CallRefusal::Identical);
        }
        if name == WEB_SEARCH_TOOL && *total > WEB_SEARCH_LIMIT {
            return Some(CallRefusal::SearchBudget);
        }
        None
    }
}

fn identical_observation(name: &str) -> String {
    format!(
        "Not run: you already ran this exact {name} call {} times in this run, and the result will not change. Answer with what you have, or change your approach with different arguments or another tool.",
        IDENTICAL_CALL_LIMIT - 1
    )
}

fn search_budget_observation() -> String {
    format!(
        "Not run: web_search was already used {WEB_SEARCH_LIMIT} times in this run. Stop searching and answer from the results you have gathered."
    )
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn refuses_repeated_call(
        &mut self,
        name: &str,
        action: &Value,
        now: Instant,
    ) -> bool {
        let (log, observation) = match self.state.call_counts.record(name, action) {
            None => return false,
            Some(CallRefusal::Identical) => (REPEAT_CALL_LOG, identical_observation(name)),
            Some(CallRefusal::SearchBudget) => (SEARCH_BUDGET_LOG, search_budget_observation()),
        };
        self.ui.log(log);
        self.apply_outcome(ActionOutcome::Continue { observation }, now);
        true
    }
}
