#[path = "support/fakes.rs"]
mod fakes;
#[path = "support/null_ui.rs"]
mod null_ui;
#[path = "support/replies.rs"]
mod replies;

use std::collections::VecDeque;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use agentic_core::agent::{
    AgentRuntime, AgentState, CompletionEvent, Continuation, Observation, TICK_INTERVAL,
};
use agentic_core::approval::Approvals;
use agentic_core::llm::ChatReply;
use fakes::{FakeLlm, Probe, RecordingExecutor, Script};
use null_ui::NullUi;
use replies::{reply_with_call, reply_with_calls, text_reply};
use serde_json::json;

type TestRuntime = AgentRuntime<RecordingExecutor, FakeLlm, NullUi>;

fn build(
    script: Script,
    async_actions: &[&str],
) -> (TestRuntime, Arc<Probe>, Sender<CompletionEvent>) {
    let probe = Arc::new(Probe::default());
    let (sender, receiver) = channel();
    let executor = RecordingExecutor {
        probe: Arc::clone(&probe),
        async_actions: async_actions.iter().map(|name| name.to_string()).collect(),
    };
    let llm = FakeLlm {
        script,
        probe: Arc::clone(&probe),
    };
    (
        AgentRuntime::new(executor, llm, NullUi, receiver).with_approvals(auto_allow()),
        probe,
        sender,
    )
}

fn queued(replies: Vec<ChatReply>) -> Script {
    Script::Queue(Mutex::new(VecDeque::from(replies)))
}

fn run_ticks(runtime: &mut TestRuntime, now: &mut Instant, count: usize) {
    for _ in 0..count {
        *now += TICK_INTERVAL;
        runtime.tick(*now);
    }
}

fn tool_messages(state: &AgentState) -> usize {
    state
        .messages
        .iter()
        .filter(|m| m["role"] == "tool")
        .count()
}

#[test]
fn scripted_run_plans_navigates_and_finishes() {
    let (mut rt, probe, _sender) = build(
        queued(vec![
            reply_with_call("plan", json!({"milestones":["open page"]})),
            reply_with_call("navigate", json!({"url":"https://example.com"})),
            reply_with_call("done", json!({"summary":"opened"})),
            reply_with_call("done", json!({"summary":"opened"})),
        ]),
        &[],
    );
    let mut now = Instant::now();
    rt.start("SYSTEM", "open example.com", now);
    run_ticks(&mut rt, &mut now, 20);
    assert!(!rt.state.running);
    assert_eq!(probe.executed_actions(), ["navigate"]);
    assert_eq!(tool_messages(&rt.state), 4);
    assert_eq!(rt.state.status_text, "Done");
    assert_eq!(probe.llm_start_count(), 4);
}

#[test]
fn queued_tool_calls_run_before_next_model_turn() {
    let (mut rt, probe, _sender) = build(
        queued(vec![
            reply_with_calls(&["click", "click", "done"]),
            reply_with_call("done", json!({"summary":"clicked"})),
        ]),
        &[],
    );
    let mut now = Instant::now();
    rt.start("SYSTEM", "two clicks", now);
    run_ticks(&mut rt, &mut now, 10);
    assert_eq!(probe.executed_actions(), ["click", "click"]);
    assert!(!rt.state.running);
    assert_eq!(probe.llm_start_count(), 2);
}

#[test]
fn json_text_reply_drives_the_executor() {
    let reply = text_reply("{\"action\":\"done\",\"summary\":\"ok\"}");
    let (mut rt, probe, _sender) = build(queued(vec![reply]), &[]);
    let mut now = Instant::now();
    rt.start("SYSTEM", "finish", now);
    run_ticks(&mut rt, &mut now, 4);
    assert!(probe.executed_actions().is_empty());
    assert!(!rt.state.running);
    assert_eq!(rt.state.status_text, "Done");
}

#[test]
fn watchdog_does_not_fire_while_llm_in_flight() {
    let (mut rt, probe, _sender) = build(Script::Hang, &[]);
    let mut now = Instant::now();
    rt.start("SYSTEM", "task", now);
    run_ticks(&mut rt, &mut now, 60);
    assert_eq!(probe.llm_start_count(), 1);
}

#[test]
fn watchdog_rearms_after_20_idle_ticks() {
    let (mut rt, _probe, _sender) = build(queued(Vec::new()), &[]);
    let mut now = Instant::now();
    rt.state.running = true;
    run_ticks(&mut rt, &mut now, 21);
    assert_eq!(rt.state.pending_at, Some(now));
}

#[test]
fn async_action_waits_for_completion_event() {
    let (mut rt, probe, sender) = build(
        queued(vec![reply_with_call("web_search", json!({}))]),
        &["web_search"],
    );
    let mut now = Instant::now();
    rt.start("SYSTEM", "search", now);
    run_ticks(&mut rt, &mut now, 5);
    assert_eq!(probe.llm_start_count(), 1);
    sender
        .send(CompletionEvent::Observation(Observation::new(
            "results", now,
        )))
        .unwrap();
    run_ticks(&mut rt, &mut now, 3);
    assert_eq!(probe.llm_start_count(), 2);
    assert_eq!(tool_messages(&rt.state), 1);
}

#[test]
fn soft_step_limit_pauses_run() {
    let (rt, probe, _sender) = build(Script::Repeat(reply_with_calls(&["click"])), &[]);
    let mut rt = rt.with_continuation(Continuation {
        auto_continue: false,
        max_cycles: 0,
    });
    rt.state.max_steps = 3;
    let mut now = Instant::now();
    rt.start("SYSTEM", "loop", now);
    run_ticks(&mut rt, &mut now, 40);
    assert!(rt.state.paused);
    assert!(!rt.state.running);
    assert_eq!(probe.llm_start_count(), 4);
}

fn auto_allow() -> Approvals {
    Approvals {
        auto_allow: true,
        ..Approvals::default()
    }
}
