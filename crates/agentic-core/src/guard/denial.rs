use std::collections::BTreeSet;

use serde_json::Value;

use super::unrecovered::{FAILURE_ACTION_SEPARATOR as ACTION_SEPARATOR, unrecovered_failures};
use super::verify::VerifyNag;
use crate::agent::AgentState;
use crate::tools::ACTION_KEY;
use crate::ui_text::{
    self, DENIAL_GATE_LOG, DENIED_SUMMARY_NOTE, FAILED_SUMMARY_NOTE, UNVERIFIED_SUMMARY_NOTE,
};

pub const DENIAL_NAG: &str = "VERIFY GATE: the user declined these actions, so they did NOT run: [{actions}]. Your final answer must not claim their results or say they succeeded. State plainly what was not done and why, then call done again.";
const NOTE_SEPARATOR: &str = "\n\n";

pub fn denied_action_names(state: &AgentState) -> Vec<String> {
    let names: BTreeSet<String> = state
        .denied_actions
        .iter()
        .filter_map(|key| serde_json::from_str::<Value>(key).ok())
        .filter_map(|action| action[ACTION_KEY].as_str().map(str::to_string))
        .collect();
    names.into_iter().collect()
}

pub fn denial_gate(state: &mut AgentState) -> Option<VerifyNag> {
    if state.denial_nagged {
        return None;
    }
    let names = denied_action_names(state);
    if names.is_empty() {
        return None;
    }
    state.denial_nagged = true;
    state.verify_nagged = true;
    let actions = names.join(ACTION_SEPARATOR);
    Some(VerifyNag {
        message: ui_text::render(DENIAL_NAG, &[("actions", &actions)]),
        log: DENIAL_GATE_LOG,
    })
}

pub fn honest_summary(state: &AgentState, summary: &str) -> String {
    let notes = summary_notes(state);
    if notes.is_empty() {
        return summary.to_string();
    }
    format!(
        "{}{NOTE_SEPARATOR}{}",
        summary.trim_end(),
        notes.join(NOTE_SEPARATOR)
    )
}

fn summary_notes(state: &AgentState) -> Vec<String> {
    let denied = denied_action_names(state);
    let failed: Vec<String> = unrecovered_failures(state)
        .into_iter()
        .filter(|name| !denied.contains(name))
        .collect();
    let mut notes = Vec::new();
    if !denied.is_empty() {
        let actions = denied.join(ACTION_SEPARATOR);
        notes.push(ui_text::render(
            DENIED_SUMMARY_NOTE,
            &[("actions", &actions)],
        ));
    }
    if !failed.is_empty() {
        let actions = failed.join(ACTION_SEPARATOR);
        notes.push(ui_text::render(
            FAILED_SUMMARY_NOTE,
            &[("actions", &actions)],
        ));
    }
    if notes.is_empty() && state.state_changed && !state.verified {
        notes.push(ui_text::render(UNVERIFIED_SUMMARY_NOTE, &[]));
    }
    notes
}
