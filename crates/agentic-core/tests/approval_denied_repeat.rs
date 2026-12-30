#[path = "support/gate_harness.rs"]
mod gate_harness;
#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;

use agentic_core::agent::DENIED_LOG;
use agentic_core::ui_text::{DENIAL_LIMIT_LOG, REPEAT_DENIED_LOG};
use gate_harness::{gate_run, tool_messages};
use replies::reply_with_call;
use serde_json::json;
use tempfile::tempdir;

const SETTLE_TICKS: usize = 3;
const DENIALS_BEFORE_LIMIT: usize = 3;

#[test]
fn a_denied_action_is_not_asked_for_again_in_the_same_run() {
    let dir = tempdir().unwrap();
    let click = || reply_with_call("click", json!({"ref":"e1"}));
    let mut gate = gate_run(dir.path(), vec![click(), click()]);
    gate.rt.deny_pending(gate.now);
    for _ in 0..SETTLE_TICKS {
        gate.rt.tick(gate.now);
    }
    assert!(gate.executor.names().is_empty());
    assert!(gate.rt.state.pending_approval.is_none());
    let lines = gate.ui.lines();
    assert_eq!(lines.iter().filter(|line| *line == DENIED_LOG).count(), 1);
    assert!(lines.iter().any(|line| line == REPEAT_DENIED_LOG));
    let tools = tool_messages(&gate.rt);
    assert!(tools[1].starts_with("The user already declined this exact action (click)"));
}

#[test]
fn a_different_action_after_a_denial_still_asks() {
    let dir = tempdir().unwrap();
    let first = reply_with_call("click", json!({"ref":"e1"}));
    let second = reply_with_call("click", json!({"ref":"e2"}));
    let mut gate = gate_run(dir.path(), vec![first, second]);
    gate.rt.deny_pending(gate.now);
    for _ in 0..SETTLE_TICKS {
        gate.rt.tick(gate.now);
    }
    assert!(gate.rt.state.pending_approval.is_some());
}

#[test]
fn approvals_stop_after_the_denial_limit() {
    let dir = tempdir().unwrap();
    let click = |target: &str| reply_with_call("click", json!({"ref": target}));
    let replies = vec![click("e1"), click("e2"), click("e3"), click("e4")];
    let mut gate = gate_run(dir.path(), replies);
    for _ in 0..DENIALS_BEFORE_LIMIT {
        gate.rt.deny_pending(gate.now);
        for _ in 0..SETTLE_TICKS {
            gate.rt.tick(gate.now);
        }
    }
    assert!(gate.rt.state.pending_approval.is_none());
    assert!(gate.executor.names().is_empty());
    assert!(gate.ui.lines().iter().any(|line| line == DENIAL_LIMIT_LOG));
    let tools = tool_messages(&gate.rt);
    assert!(
        tools
            .last()
            .unwrap()
            .starts_with("Not run: the user has already declined")
    );
}
