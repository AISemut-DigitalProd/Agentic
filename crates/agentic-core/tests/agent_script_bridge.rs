#[path = "support/file_support.rs"]
mod file_support;
#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/script_harness.rs"]
mod script_harness;
#[path = "support/stub_ports.rs"]
mod stub_ports;

use std::time::Instant;

use agentic_core::safety::unfence;
use script_harness::{EXTRACTED, NAVIGATED, PAGE_URL, settle, start};
use serde_json::{Value, json};
use stub_ports::tool_contents;

fn run_to_result(requests: Vec<Value>, auto_allow: bool) -> (Value, Vec<String>) {
    let (mut rt, executed) = start(requests, auto_allow);
    settle(&mut rt, |rt| rt.state.pending_approval.is_some());
    rt.allow_pending(false, Instant::now());
    settle(&mut rt, |rt| !tool_contents(rt).is_empty());
    let result = serde_json::from_str(&unfence(&tool_contents(&rt)[0])).unwrap();
    let executed = executed.lock().unwrap().clone();
    (result, executed)
}

#[test]
fn script_calls_navigate_and_web_extract_through_the_runtime() {
    let requests = vec![
        json!({"id": 1, "tool": "navigate", "args": {"url": PAGE_URL}}),
        json!({"id": 2, "tool": "web_extract", "args": {"url": PAGE_URL}}),
    ];
    let (result, executed) = run_to_result(requests, true);
    assert_eq!(executed, ["navigate", "web_extract"]);
    assert_eq!(result["calls"], 2);
    let output = result["output"].as_str().unwrap();
    assert!(output.contains(NAVIGATED));
    assert!(output.contains(EXTRACTED));
}

#[test]
fn script_cannot_type_credentials_past_the_runtime_guard() {
    let typing = json!({"mark": 1, "field": "password", "text": "hunter2"});
    let requests = vec![json!({"id": 1, "tool": "type_mark", "args": typing})];
    let (result, executed) = run_to_result(requests, true);
    assert!(executed.is_empty());
    assert_eq!(result["calls"], 1);
}
