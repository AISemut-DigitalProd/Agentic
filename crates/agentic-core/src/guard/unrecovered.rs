use std::collections::BTreeSet;

use super::verify::VerifyNag;
use crate::agent::AgentState;
use crate::ui_text::{self, FAILURE_GATE_LOG};

pub const FAILURE_NAG: &str = "VERIFY GATE: these actions failed and were never retried successfully: [{actions}]. Your final answer must not claim their results. Either retry them another way, or state plainly what failed and what is missing, then call done again.";
pub const FAILURE_ACTION_SEPARATOR: &str = ", ";

pub fn unrecovered_failures(state: &AgentState) -> Vec<String> {
    let names: BTreeSet<String> = state
        .failed_tool_traces
        .iter()
        .map(|(name, _)| name.clone())
        .filter(|name| !state.succeeded_tool_names.contains(name))
        .collect();
    names.into_iter().collect()
}

pub fn failure_gate(state: &mut AgentState) -> Option<VerifyNag> {
    if state.failure_nagged {
        return None;
    }
    let names = unrecovered_failures(state);
    if names.is_empty() {
        return None;
    }
    state.failure_nagged = true;
    let actions = names.join(FAILURE_ACTION_SEPARATOR);
    Some(VerifyNag {
        message: ui_text::render(FAILURE_NAG, &[("actions", &actions)]),
        log: FAILURE_GATE_LOG,
    })
}
