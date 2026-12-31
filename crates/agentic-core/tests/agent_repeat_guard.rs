#[path = "support/fakes.rs"]
mod fakes;
#[path = "support/null_ui.rs"]
mod null_ui;
#[path = "support/replies.rs"]
mod replies;

use std::collections::VecDeque;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use agentic_core::agent::{AgentRuntime, AgentState, TICK_INTERVAL};
use agentic_core::approval::Approvals;
use agentic_core::llm::ChatReply;
use fakes::{FakeLlm, Probe, RecordingExecutor, Script};
use null_ui::NullUi;
use replies::reply_with_call;
use serde_json::json;

type TestRuntime = AgentRuntime<RecordingExecutor, FakeLlm, NullUi>;

const RUN_TICKS: usize = 80;
const SEARCH_LIMIT: usize = 8;

fn build(replies: Vec<ChatReply>) -> (TestRuntime, Arc<Probe>) {
    let probe = Arc::new(Probe::default());
    let (_sender, receiver) = channel();
    let executor = RecordingExecutor {
        probe: Arc::clone(&probe),
        async_actions: Vec::new(),
    };
    let llm = FakeLlm {
        script: Script::Queue(Mutex::new(VecDeque::from(replies))),
        probe: Arc::clone(&probe),
    };
    let approvals = Approvals {
        auto_allow: true,
        ..Approvals::default()
    };
    (
        AgentRuntime::new(executor, llm, NullUi, receiver).with_approvals(approvals),
        probe,
    )
}

fn run_task(runtime: &mut TestRuntime, task: &str) {
    let mut now = Instant::now();
    runtime.start("SYSTEM", task, now);
    for _ in 0..RUN_TICKS {
        now += TICK_INTERVAL;
        runtime.tick(now);
    }
}

fn finish() -> ChatReply {
    reply_with_call("done", json!({"summary": "finished"}))
}

fn tool_results(state: &AgentState) -> Vec<String> {
    state
        .messages
        .iter()
        .filter(|message| message["role"] == "tool")
        .map(|message| message["content"].as_str().unwrap_or_default().to_string())
        .collect()
}

fn search_with(query: &str) -> ChatReply {
    reply_with_call("web_search", json!({"query": query}))
}

#[test]
fn third_identical_call_is_not_executed() {
    let (mut runtime, probe) = build(vec![
        search_with("rust"),
        search_with("rust"),
        search_with("rust"),
        finish(),
    ]);
    run_task(&mut runtime, "search");
    assert_eq!(probe.executed_actions(), ["web_search", "web_search"]);
    let results = tool_results(&runtime.state);
    assert!(results.iter().any(|text| text.contains("already ran")));
}

#[test]
fn different_arguments_are_not_counted_as_repeats() {
    let (mut runtime, probe) = build(vec![
        search_with("rust"),
        search_with("go"),
        search_with("zig"),
        finish(),
    ]);
    run_task(&mut runtime, "search");
    assert_eq!(probe.executed_actions().len(), 3);
}

#[test]
fn reordered_keys_and_volatile_fields_count_as_identical() {
    let (mut runtime, probe) = build(vec![
        reply_with_call("web_search", json!({"query": "a", "limit": 1})),
        reply_with_call("web_search", json!({"limit": 1, "query": "a", "why": "x"})),
        reply_with_call("web_search", json!({"query": "a", "limit": 1, "why": "y"})),
        finish(),
    ]);
    run_task(&mut runtime, "search");
    assert_eq!(probe.executed_actions().len(), 2);
}

#[test]
fn web_search_is_refused_after_the_run_budget() {
    let mut replies: Vec<ChatReply> = (0..SEARCH_LIMIT + 2)
        .map(|index| search_with(&format!("query {index}")))
        .collect();
    replies.push(finish());
    let (mut runtime, probe) = build(replies);
    run_task(&mut runtime, "search a lot");
    assert_eq!(probe.executed_actions().len(), SEARCH_LIMIT);
    let results = tool_results(&runtime.state);
    assert!(
        results
            .iter()
            .any(|text| text.contains("answer from the results"))
    );
}

#[test]
fn counters_reset_for_each_run() {
    let (mut runtime, probe) = build(vec![
        search_with("rust"),
        search_with("rust"),
        finish(),
        search_with("rust"),
        search_with("rust"),
        finish(),
    ]);
    run_task(&mut runtime, "first");
    run_task(&mut runtime, "second");
    assert_eq!(probe.executed_actions().len(), 4);
}
