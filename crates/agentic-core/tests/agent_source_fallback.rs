#[path = "support/recording_ui.rs"]
mod recording_ui;

use std::sync::mpsc::{Sender, channel};
use std::time::Instant;

use agentic_core::agent::{
    ActionExecutor, ActionOutcome, AgentRuntime, CompletionEvent, Failure, LlmPort,
    MAX_BLOCKED_SOURCES, Observation, ReplySlot, fill_slot,
};
use agentic_core::llm::{ChatReply, ToolCall};
use recording_ui::RecordingUi;
use serde_json::{Value, json};

const REFUSED_DETAIL: &str = "HTTP 401 Unauthorized";
const LOGIN_DETAIL: &str = "login required";
const SKIPPED_PREFIX: &str = "↪ web_extract: the source refused automated access";
const NOTICE_PREFIX: &str = "💡 The run was stopped automatically:";

struct AsyncExecutor;

impl ActionExecutor for AsyncExecutor {
    fn execute(&mut self, _action: &Value) -> ActionOutcome {
        ActionOutcome::Async
    }
}

struct ScrollCall;

impl LlmPort for ScrollCall {
    fn start(&self, _messages: Vec<Value>, sink: ReplySlot) {
        let call = ToolCall {
            id: "call_0".into(),
            name: "scroll".into(),
            arguments: json!({}),
        };
        let reply = ChatReply {
            tool_calls: vec![call],
            used_native_tools: true,
            ..Default::default()
        };
        fill_slot(&sink, Ok(reply));
    }
}

type Runtime = AgentRuntime<AsyncExecutor, ScrollCall, RecordingUi>;

fn started() -> (Runtime, RecordingUi, Sender<CompletionEvent>, Instant) {
    let ui = RecordingUi::default();
    let (sender, receiver) = channel();
    let mut rt = AgentRuntime::new(AsyncExecutor, ScrollCall, ui.clone(), receiver);
    let now = Instant::now();
    rt.start("", "task", now);
    rt.tick(now);
    rt.tick(now);
    (rt, ui, sender, now)
}

fn fail(rt: &mut Runtime, sender: &Sender<CompletionEvent>, now: Instant, key: &str, detail: &str) {
    let failure = Failure {
        key: key.into(),
        detail: detail.into(),
    };
    let observation =
        Observation::new(format!("{key} failed: {detail}"), now).failed(Some(failure));
    sender
        .send(CompletionEvent::Observation(observation))
        .unwrap();
    rt.tick(now);
    rt.state.tool_loop.reset();
    rt.tick(now);
    rt.tick(now);
}

fn logged(ui: &RecordingUi, prefix: &str) -> usize {
    ui.lines()
        .iter()
        .filter(|line| line.starts_with(prefix))
        .count()
}

#[test]
fn a_refused_research_source_is_skipped_without_pausing() {
    let (mut rt, ui, sender, now) = started();
    fail(&mut rt, &sender, now, "web_extract", REFUSED_DETAIL);
    assert!(rt.state.running);
    assert!(!rt.state.paused);
    assert_eq!(rt.state.blocked_sources, 1);
    assert_eq!(logged(&ui, SKIPPED_PREFIX), 1);
}

#[test]
fn every_source_refusing_stops_the_run_with_a_notice() {
    let (mut rt, ui, sender, now) = started();
    for _ in 0..MAX_BLOCKED_SOURCES {
        fail(&mut rt, &sender, now, "web_extract", REFUSED_DETAIL);
    }
    assert!(!rt.state.running);
    assert!(!rt.state.paused);
    assert_eq!(
        rt.state.status_text,
        "Stopped (every source refused access)"
    );
    assert_eq!(logged(&ui, NOTICE_PREFIX), 1);
}

#[test]
fn a_browser_sign_in_still_waits_for_the_user() {
    let (mut rt, ui, sender, now) = started();
    fail(&mut rt, &sender, now, "click", LOGIN_DETAIL);
    assert!(!rt.state.running);
    assert!(rt.state.paused);
    assert_eq!(logged(&ui, "⏸ Needs your action:"), 1);
}
