use agentic_core::agent::AgentState;
use agentic_core::guard::{denial_gate, denied_action_names, honest_summary};
use agentic_core::ui_text::{Locale, set_active_locale};
use serde_json::json;

const CLAIM: &str = "Saved to notes.md.";

fn denied_state() -> AgentState {
    let mut state = AgentState::default();
    for action in [
        json!({"action": "write_file", "path": "notes.md"}),
        json!({"action": "navigate", "url": "https://example.com"}),
    ] {
        state.denied_actions.insert(action.to_string());
    }
    state
}

#[test]
fn denied_names_are_sorted_and_unique() {
    let mut state = denied_state();
    state
        .denied_actions
        .insert(json!({"action": "write_file", "path": "other.md"}).to_string());
    assert_eq!(denied_action_names(&state), ["navigate", "write_file"]);
}

#[test]
fn denial_gate_nags_once_and_skips_the_evidence_nag() {
    let mut state = denied_state();
    let nag = denial_gate(&mut state).expect("denial nag");
    assert!(nag.message.contains("navigate, write_file"));
    assert!(state.verify_nagged);
    assert!(denial_gate(&mut state).is_none());
}

#[test]
fn denial_gate_is_silent_without_denials() {
    assert!(denial_gate(&mut AgentState::default()).is_none());
}

#[test]
fn summary_flags_declined_actions() {
    set_active_locale(Locale::English);
    let summary = honest_summary(&denied_state(), CLAIM);
    assert!(summary.starts_with(CLAIM));
    assert!(summary.ends_with("permission was declined: navigate, write_file"));
}

#[test]
fn summary_flags_unverified_changes() {
    set_active_locale(Locale::English);
    let state = AgentState {
        state_changed: true,
        ..AgentState::default()
    };
    assert!(honest_summary(&state, CLAIM).contains("not verified"));
}

#[test]
fn verified_summary_is_unchanged() {
    let state = AgentState {
        state_changed: true,
        verified: true,
        ..AgentState::default()
    };
    assert_eq!(honest_summary(&state, CLAIM), CLAIM);
}
