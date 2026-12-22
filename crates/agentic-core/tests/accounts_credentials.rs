#[path = "support/gate_harness.rs"]
mod gate_harness;
#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;

use agentic_core::approval::{CREDENTIAL_REFUSAL, account_action_risky, refuse_credential_entry};
use gate_harness::{gate_run, tool_messages};
use replies::reply_with_call;
use serde_json::json;
use tempfile::tempdir;

#[test]
fn typing_into_a_password_field_is_refused() {
    let action = json!({"action": "type", "selector": "input#password", "text": "x"});
    assert_eq!(
        refuse_credential_entry("type", &action),
        Some(CREDENTIAL_REFUSAL)
    );
    let indonesian = json!({"action": "type", "label": "Kata sandi", "text": "x"});
    assert_eq!(
        refuse_credential_entry("type", &indonesian),
        Some(CREDENTIAL_REFUSAL)
    );
}

#[test]
fn credential_looking_text_is_refused() {
    let action = json!({"action": "type", "ref": "e1", "text": "my password is hunter2"});
    assert_eq!(
        refuse_credential_entry("type", &action),
        Some(CREDENTIAL_REFUSAL)
    );
}

#[test]
fn ordinary_typing_is_allowed() {
    let action = json!({"action": "type", "ref": "e1", "text": "invoice 2024"});
    assert_eq!(refuse_credential_entry("type", &action), None);
}

#[test]
fn non_typing_tools_are_never_refused() {
    let action = json!({"action": "click", "selector": "button.password-reset"});
    assert_eq!(refuse_credential_entry("click", &action), None);
}

#[test]
fn account_risk_words_are_detected() {
    assert!(account_action_risky(&json!({"text": "Pay now"})));
    assert!(account_action_risky(&json!({"text": "Hapus akun"})));
    assert!(!account_action_risky(&json!({"text": "View invoice"})));
}

#[test]
fn runtime_refuses_password_typing_without_executing() {
    let dir = tempdir().unwrap();
    let gate = gate_run(
        dir.path(),
        vec![reply_with_call(
            "type",
            json!({"ref": "password", "text": "secret"}),
        )],
    );
    assert!(gate.executor.names().is_empty());
    assert_eq!(tool_messages(&gate.rt), [CREDENTIAL_REFUSAL]);
}
