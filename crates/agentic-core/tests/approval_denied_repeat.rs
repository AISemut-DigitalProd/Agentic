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

const WORKAROUND_TOOLS: [&str; 4] = ["execute_rust", "run_script", "run_code", "execute_python"];

#[test]
fn the_first_workaround_after_a_denial_ends_the_run_with_a_final_answer() {
    let dir = tempdir().unwrap();
    let mut replies = vec![reply_with_call("open_path", json!({"path": "/tmp/x"}))];
    for tool in WORKAROUND_TOOLS {
        replies.push(reply_with_call(tool, json!({"code": "print(1)"})));
    }
    let mut gate = gate_run(dir.path(), replies);
    gate.rt.deny_pending(gate.now);
    for _ in 0..WORKAROUND_TOOLS.len() * SETTLE_TICKS {
        gate.rt.tick(gate.now);
    }
    assert!(gate.executor.names().is_empty());
    assert!(gate.rt.state.pending_approval.is_none());
    assert!(!gate.rt.state.running);
    let answer = gate.rt.state.final_answer.clone().unwrap();
    assert!(answer.contains("You declined open_path"));
    assert!(answer.contains("Nothing more was done"));
    let blocked = tool_messages(&gate.rt)
        .iter()
        .filter(|message| message.starts_with("ok: done You declined open_path"))
        .count();
    assert_eq!(blocked, 1);
}

#[test]
fn the_same_code_tool_with_new_code_after_a_denial_ends_the_run() {
    let dir = tempdir().unwrap();
    let run = |code: &str| reply_with_call("execute_rust", json!({"code": code}));
    let mut gate = gate_run(dir.path(), vec![run("remove_all()"), run("remove_each()")]);
    gate.rt.deny_pending(gate.now);
    for _ in 0..SETTLE_TICKS {
        gate.rt.tick(gate.now);
    }
    assert!(gate.executor.names().is_empty());
    assert!(gate.rt.state.pending_approval.is_none());
    let answer = gate.rt.state.final_answer.clone().unwrap();
    assert!(answer.contains("You declined execute_rust"));
}
