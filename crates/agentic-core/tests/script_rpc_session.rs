use std::collections::VecDeque;

use agentic_core::approval::{Approvals, ConsentRequest, Grants};
use agentic_core::script_rpc::{
    ApprovalPort, Dispatcher, MAX_CALLS_PER_SCRIPT, MAX_OUTPUT_BYTES, ScriptProcess, ToolHost,
    run_script_session,
};
use serde_json::{Value, json};

const FETCH_BODY: &str = "page body";
const FINAL_OUTPUT: &str = "done";

struct FakeProcess {
    incoming: VecDeque<String>,
    sent: Vec<String>,
}

impl FakeProcess {
    fn with_lines(lines: Vec<String>) -> Self {
        Self {
            incoming: lines.into(),
            sent: Vec::new(),
        }
    }

    fn replies(&self) -> Vec<Value> {
        self.sent
            .iter()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }
}

impl ScriptProcess for FakeProcess {
    fn spawn(&mut self, _language: &str, _source: &str) -> Result<(), String> {
        Ok(())
    }

    fn send_line(&mut self, line: &str) -> Result<(), String> {
        self.sent.push(line.to_string());
        Ok(())
    }

    fn recv_line(&mut self) -> Option<String> {
        self.incoming.pop_front()
    }

    fn finish(&mut self) -> String {
        FINAL_OUTPUT.to_string()
    }
}

struct FakeHost {
    body: String,
}

impl ToolHost for FakeHost {
    fn call(&mut self, _tool: &str, _args: &Value) -> Result<Value, String> {
        Ok(json!(self.body))
    }
}

struct FixedApprover(bool);

impl ApprovalPort for FixedApprover {
    fn confirm(&mut self, _request: &ConsentRequest) -> bool {
        self.0
    }
}

fn call_line(id: u64, tool: &str, args: Value) -> String {
    json!({ "id": id, "tool": tool, "args": args }).to_string()
}

fn run(lines: Vec<String>, approve: bool) -> (FakeProcess, usize) {
    run_with_body(lines, approve, FETCH_BODY.to_string())
}

fn run_with_body(lines: Vec<String>, approve: bool, body: String) -> (FakeProcess, usize) {
    let approvals = Approvals::default();
    let mut dispatcher = Dispatcher::new(
        FakeHost { body },
        FixedApprover(approve),
        &approvals,
        Grants::default(),
    );
    let mut process = FakeProcess::with_lines(lines);
    let outcome = run_script_session(&mut process, &mut dispatcher, "python", "print()");
    assert_eq!(outcome.output, FINAL_OUTPUT);
    (process, outcome.calls)
}

#[test]
fn allowlisted_call_returns_tool_result() {
    let line = call_line(1, "read_file", json!({ "path": "a.txt" }));
    let (process, calls) = run(vec![line], false);
    assert_eq!(calls, 1);
    assert_eq!(
        process.replies(),
        vec![json!({ "id": 1, "ok": FETCH_BODY })]
    );
}

#[test]
fn url_tool_is_blocked_without_consent() {
    let line = call_line(
        1,
        "open_tab",
        json!({ "url": "https://shop.example.test/p/1" }),
    );
    let (process, calls) = run(vec![line], false);
    assert_eq!(calls, 0);
    assert!(process.replies()[0]["error"].is_string());
}

#[test]
fn unknown_tool_is_rejected() {
    let (process, calls) = run(vec![call_line(2, "run_shell", json!({}))], true);
    assert_eq!(calls, 0);
    let reply = &process.replies()[0];
    assert_eq!(reply["id"], 2);
    assert!(reply["error"].as_str().unwrap().contains("not allowed"));
}

#[test]
fn risky_tool_is_blocked_when_approval_denies() {
    let line = call_line(3, "click_mark", json!({ "mark": 4 }));
    let (process, calls) = run(vec![line], false);
    assert_eq!(calls, 0);
    assert!(
        process.replies()[0]["error"]
            .as_str()
            .unwrap()
            .contains("not approved")
    );
}

#[test]
fn risky_tool_runs_when_approval_grants() {
    let line = call_line(4, "click_mark", json!({ "mark": 4 }));
    let (process, calls) = run(vec![line], true);
    assert_eq!(calls, 1);
    assert_eq!(process.replies()[0]["ok"], FETCH_BODY);
}

#[test]
fn call_limit_is_enforced() {
    let lines = (0..=MAX_CALLS_PER_SCRIPT as u64)
        .map(|id| call_line(id, "read_file", json!({ "path": "a.txt" })))
        .collect();
    let (process, calls) = run(lines, false);
    assert_eq!(calls, MAX_CALLS_PER_SCRIPT);
    let replies = process.replies();
    assert_eq!(replies.len(), MAX_CALLS_PER_SCRIPT + 1);
    assert!(
        replies.last().unwrap()["error"]
            .as_str()
            .unwrap()
            .contains("call limit")
    );
}

#[test]
fn malformed_line_gets_error_and_session_continues() {
    let lines = vec![
        "not json".to_string(),
        call_line(5, "list_dir", json!({ "path": "." })),
    ];
    let (process, calls) = run(lines, false);
    assert_eq!(calls, 1);
    let replies = process.replies();
    assert!(replies[0]["error"].as_str().unwrap().contains("malformed"));
    assert_eq!(replies[1]["ok"], FETCH_BODY);
}

#[test]
fn output_limit_stops_further_calls() {
    let body = "x".repeat(MAX_OUTPUT_BYTES);
    let lines = vec![
        call_line(6, "read_file", json!({ "path": "big.txt" })),
        call_line(7, "read_file", json!({ "path": "big.txt" })),
    ];
    let (process, calls) = run_with_body(lines, false, body);
    assert_eq!(calls, 1);
    let replies = process.replies();
    assert!(
        replies[1]["error"]
            .as_str()
            .unwrap()
            .contains("output limit")
    );
}
