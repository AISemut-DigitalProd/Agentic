#[path = "support/gate_harness.rs"]
mod gate_harness;
#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;

use agentic_core::agent::{APPROVAL_EXPIRED_LOG, DENIED_LOG};
use agentic_core::approval::Approvals;
use agentic_core::settings::AppPaths;
use gate_harness::{PAGE_HOST, ViewExecutor, gate_run, gate_run_with, tool_messages};
use replies::{reply_with_call, reply_with_calls, text_reply};
use serde_json::json;
use tempfile::tempdir;

#[test]
fn write_action_waits_for_permission() {
    let dir = tempdir().unwrap();
    let gate = gate_run(
        dir.path(),
        vec![reply_with_call("click", json!({"ref":"e1"}))],
    );
    assert!(gate.executor.names().is_empty());
    assert!(!gate.rt.state.running);
    let payload = gate.rt.hydrate_payload();
    assert_eq!(payload["pending"], format!("ref=e1 ({PAGE_HOST})"));
    assert_eq!(payload["status"], "Waiting for permission");
    assert_eq!(payload["canRememberApproval"], true);
    assert_eq!(payload["pendingSummary"]["tool"], "click");
    assert_eq!(payload["pendingSummary"]["host"], PAGE_HOST);
    assert_eq!(payload["pendingArguments"], json!({"ref":"e1"}));
}

#[test]
fn approval_card_shows_the_full_payload_of_any_gated_tool() {
    let dir = tempdir().unwrap();
    let content = "x".repeat(2500);
    let write = json!({"path":"notes.txt","content":content,"why":"save notes"});
    let gate = gate_run(dir.path(), vec![reply_with_call("write_file", write)]);
    let payload = gate.rt.hydrate_payload();
    let shown = &payload["pendingArguments"];
    assert_eq!(shown["path"], "notes.txt");
    assert!(shown["content"].as_str().unwrap().ends_with("[+500 chars]"));
    assert!(shown.get("why").is_none());
    assert_eq!(payload["pendingSummary"]["reason"], "save notes");
    assert_eq!(payload["pendingSummary"]["risk"], "write");
}

#[test]
fn allow_once_runs_held_action_and_resumes() {
    let dir = tempdir().unwrap();
    let mut gate = gate_run(
        dir.path(),
        vec![reply_with_call("click", json!({"ref":"e1"}))],
    );
    gate.rt.allow_pending(false, gate.now);
    assert_eq!(gate.executor.names(), ["click"]);
    assert!(gate.rt.state.running);
    assert_eq!(tool_messages(&gate.rt), ["click ok"]);
    assert!(gate.rt.state.grants.allow_once.is_none());
    assert!(!dir.path().join("data/approvals.json").exists());
}

#[test]
fn always_on_browser_write_is_remembered_per_site() {
    let dir = tempdir().unwrap();
    let mut gate = gate_run(
        dir.path(),
        vec![reply_with_call("click", json!({"ref":"e1"}))],
    );
    gate.rt.allow_pending(true, gate.now);
    assert_eq!(gate.executor.names(), ["click"]);
    let again = gate_run(
        dir.path(),
        vec![reply_with_call("click", json!({"ref":"e2"}))],
    );
    assert_eq!(again.executor.names(), ["click"]);
    let typed = gate_run(
        dir.path(),
        vec![reply_with_call("type", json!({"ref":"e3"}))],
    );
    assert!(typed.executor.names().is_empty());
}

#[test]
fn always_on_python_is_never_saved_and_lasts_only_for_the_run() {
    let dir = tempdir().unwrap();
    let python = reply_with_call("execute_python", json!({"code":"print(1)"}));
    let mut gate = gate_run(dir.path(), vec![python]);
    assert_eq!(
        gate.rt.hydrate_payload()["pendingArguments"]["code"],
        "print(1)"
    );
    gate.rt.allow_pending(true, gate.now);
    assert!(gate.rt.state.grants.allow_all);
    assert!(!dir.path().join("data/approvals.json").exists());
    let store = Approvals::from_paths(&AppPaths::at(dir.path()), false).store;
    assert!(store.remember("python.execute", "session", true).is_err());
    assert!(store.remember("rust.execute", "local", true).is_err());
    gate.rt.stop();
    assert!(!gate.rt.state.grants.allow_all);
}

#[test]
fn always_allow_on_a_high_risk_tool_covers_only_that_tool() {
    let dir = tempdir().unwrap();
    let open_app = reply_with_call("open_app", json!({"name_or_path":"gedit"}));
    let open_again = reply_with_call("open_app", json!({"name_or_path":"gedit"}));
    let open_path = reply_with_call("open_path", json!({"path":"Documents"}));
    let mut gate = gate_run(dir.path(), vec![open_app, open_again, open_path]);
    gate.rt.allow_pending(true, gate.now);
    for _ in 0..8 {
        gate.rt.tick(gate.now);
    }
    assert_eq!(gate.executor.names(), ["open_app", "open_app"]);
    assert!(gate.rt.state.pending_approval.is_some());
    assert!(!gate.rt.state.grants.allow_all);
    assert!(!Approvals::default().auto_allow);
}

#[test]
fn approval_expires_when_the_page_changes() {
    let dir = tempdir().unwrap();
    let mut gate = gate_run(
        dir.path(),
        vec![reply_with_call("click", json!({"ref":"e1"}))],
    );
    gate.executor.move_to("https://example.test/other");
    gate.rt.allow_pending(false, gate.now);
    assert!(gate.executor.names().is_empty());
    assert!(
        gate.ui
            .lines()
            .iter()
            .any(|line| line == APPROVAL_EXPIRED_LOG)
    );
    assert!(gate.rt.state.pending_approval.is_none());
}

#[test]
fn approval_on_a_blank_tab_still_runs_when_nothing_changed() {
    let dir = tempdir().unwrap();
    let blank_tab = ViewExecutor::default();
    *blank_tab.view.lock().unwrap() = None;
    let navigate = reply_with_call("navigate", json!({"url":"https://example.test/"}));
    let mut gate = gate_run_with(dir.path(), vec![navigate], blank_tab);
    assert!(gate.rt.state.pending_approval.is_some());
    gate.rt.allow_pending(false, gate.now);
    assert_eq!(gate.executor.names(), ["navigate"]);
}

#[test]
fn deny_reports_to_the_model_and_skips_queued_calls() {
    let dir = tempdir().unwrap();
    let mut gate = gate_run(dir.path(), vec![reply_with_calls(&["click", "type"])]);
    gate.rt.deny_pending(gate.now);
    assert!(gate.executor.names().is_empty());
    assert!(gate.ui.lines().iter().any(|line| line == DENIED_LOG));
    let tools = tool_messages(&gate.rt);
    assert!(tools[0].starts_with("User declined this action (click), so it did not run."));
    assert!(tools[1].starts_with("Skipped after another call was declined."));
    assert!(gate.rt.state.running);
}

#[test]
fn navigate_asks_only_when_the_host_changes() {
    let dir = tempdir().unwrap();
    let same = json!({"url":"https://example.test/next"});
    let gate = gate_run(dir.path(), vec![reply_with_call("navigate", same)]);
    assert_eq!(gate.executor.names(), ["navigate"]);
    let other = json!({"url":"https://other.test/"});
    let gate = gate_run(dir.path(), vec![reply_with_call("navigate", other)]);
    assert!(gate.executor.names().is_empty());
    assert_eq!(
        gate.rt.hydrate_payload()["pending"],
        "url=https://other.test/ (other.test)"
    );
}

#[test]
fn read_only_and_read_risk_tools_run_without_asking() {
    let dir = tempdir().unwrap();
    let gate = gate_run(dir.path(), vec![reply_with_calls(&["scroll", "list_tabs"])]);
    let mut gate = gate;
    gate.rt.tick(gate.now);
    assert_eq!(gate.executor.names(), ["scroll", "list_tabs"]);
}

#[test]
fn json_text_actions_pass_through_the_same_gate() {
    let dir = tempdir().unwrap();
    let reply = text_reply("{\"action\":\"click\",\"ref\":\"e1\"}");
    let gate = gate_run(dir.path(), vec![reply]);
    assert!(gate.executor.names().is_empty());
    assert!(gate.rt.state.pending_approval.is_some());
}
