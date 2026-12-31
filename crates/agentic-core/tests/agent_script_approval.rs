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

use std::time::{Duration, Instant};

use agentic_core::agent::SCRIPT_APPROVAL_TIMEOUT;
use agentic_core::safety::unfence;
use script_harness::{BridgeRuntime, Recorded, settle, start};
use serde_json::{Value, json};
use stub_ports::tool_contents;

const OTHER_OUTPUT: &str = "other";
const PAST_DEADLINE: Duration = Duration::from_secs(1);

fn click_request() -> Vec<Value> {
    vec![json!({"id": 1, "tool": "click_mark", "args": {"mark": 1}})]
}

fn reach_script_approval() -> (BridgeRuntime, Recorded) {
    let (mut rt, executed) = start(click_request(), false);
    settle(&mut rt, |rt| rt.state.pending_approval.is_some());
    rt.allow_pending(false, Instant::now());
    settle(&mut rt, |rt| rt.state.script_approval.is_some());
    (rt, executed)
}

fn script_result(rt: &mut BridgeRuntime) -> Value {
    settle(rt, |rt| !tool_contents(rt).is_empty());
    serde_json::from_str(&unfence(&tool_contents(rt)[0])).unwrap()
}

#[test]
fn uncovered_script_call_raises_the_interactive_approval_card() {
    let (rt, executed) = reach_script_approval();
    let pending = rt.state.pending_approval.as_ref().unwrap();
    assert_eq!(pending.request.tool, "click_mark");
    assert!(executed.lock().unwrap().is_empty());
}

#[test]
fn allowing_the_card_runs_the_script_call() {
    let (mut rt, executed) = reach_script_approval();
    rt.allow_pending(false, Instant::now());
    let result = script_result(&mut rt);
    assert_eq!(*executed.lock().unwrap(), ["click"]);
    assert!(result["output"].as_str().unwrap().contains(OTHER_OUTPUT));
    assert!(rt.state.pending_approval.is_none());
}

#[test]
fn denying_the_card_blocks_the_script_call() {
    let (mut rt, executed) = reach_script_approval();
    rt.deny_pending(Instant::now());
    let result = script_result(&mut rt);
    assert!(executed.lock().unwrap().is_empty());
    assert!(!result["output"].as_str().unwrap().contains(OTHER_OUTPUT));
    assert!(rt.state.pending_approval.is_none());
}

#[test]
fn an_unanswered_card_times_out_and_denies() {
    let (mut rt, executed) = reach_script_approval();
    rt.tick(Instant::now() + SCRIPT_APPROVAL_TIMEOUT + PAST_DEADLINE);
    let result = script_result(&mut rt);
    assert!(executed.lock().unwrap().is_empty());
    assert!(!result["output"].as_str().unwrap().contains(OTHER_OUTPUT));
    assert!(rt.state.pending_approval.is_none());
    assert!(rt.state.script_approval.is_none());
}
