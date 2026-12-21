#![allow(dead_code)]
#[path = "support/completion_runtime.rs"]
mod completion_runtime;
#[path = "support/fakes.rs"]
mod fakes;
#[path = "support/null_ui.rs"]
mod null_ui;
#[path = "support/replies.rs"]
mod replies;

use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use agentic_core::agent::{AgentRuntime, CompletionEvent, Observation};
use agentic_core::context::live_context_message;
use completion_runtime::started;
use fakes::{FakeLlm, Probe, RecordingExecutor, Script};
use null_ui::NullUi;
use replies::reply_with_call;
use serde_json::json;

#[test]
fn awaiting_completion_never_restarts_the_model() {
    let (mut rt, probe, _sender, now) = started("click");
    for _ in 0..60 {
        rt.tick(now);
    }
    assert!(rt.state.awaiting_completion);
    assert_eq!(probe.llm_start_count(), 1);
}

#[test]
fn completion_during_a_running_turn_is_kept_as_context() {
    let probe = Arc::new(Probe::default());
    let (sender, receiver) = channel();
    let executor = RecordingExecutor {
        probe: Arc::clone(&probe),
        async_actions: Vec::new(),
    };
    let llm = FakeLlm {
        script: Script::Hang,
        probe: Arc::clone(&probe),
    };
    let mut rt = AgentRuntime::new(executor, llm, NullUi, receiver);
    let now = Instant::now();
    rt.start("SYSTEM", "task", now);
    rt.tick(now);
    let observation = Observation::new("late result", now);
    sender
        .send(CompletionEvent::Observation(observation))
        .unwrap();
    rt.tick(now);
    assert_eq!(rt.state.messages.last().unwrap()["content"], "late result");
}

#[test]
fn advance_waits_while_collecting() {
    let reply = reply_with_call("done", json!({"summary": "ok"}));
    let probe = Arc::new(Probe::default());
    let (sender, receiver) = channel();
    let executor = RecordingExecutor {
        probe: Arc::clone(&probe),
        async_actions: Vec::new(),
    };
    let llm = FakeLlm {
        script: Script::Queue(Mutex::new([reply].into())),
        probe: Arc::clone(&probe),
    };
    let mut rt = AgentRuntime::new(executor, llm, NullUi, receiver);
    let now = Instant::now();
    rt.start("SYSTEM", "bandingkan", now);
    rt.state.collecting = 1;
    (0..30).for_each(|_| rt.tick(now));
    assert_eq!(probe.llm_start_count(), 0);
    let payload = json!({"title": "A", "url": "https://a.dev", "text": "isi"}).to_string();
    let message = live_context_message(0, &payload);
    sender.send(CompletionEvent::LiveContext(message)).unwrap();
    rt.tick(now);
    rt.tick(now);
    assert_eq!(probe.llm_start_count(), 1);
    let context = rt.state.messages[2]["content"].as_str().unwrap();
    assert!(context.starts_with("<untrusted_page>\nLive context [t1]"));
}
