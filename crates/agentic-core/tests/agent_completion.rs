#[path = "support/fakes.rs"]
mod fakes;
#[path = "support/null_ui.rs"]
mod null_ui;
#[path = "support/replies.rs"]
mod replies;

use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use agentic_core::agent::{AgentRuntime, CompletionEvent, Observation};
use agentic_core::context::live_context_message;
use fakes::{FakeLlm, Probe, RecordingExecutor, Script};
use null_ui::NullUi;
use replies::{reply_with_call, text_reply};
use serde_json::json;

type TestRuntime = AgentRuntime<RecordingExecutor, FakeLlm, NullUi>;

const CLICK_WAIT: Duration = Duration::from_millis(1100);
const IMAGE_URL: &str = "data:image/png;base64,AAAA";

fn started(action: &str) -> (TestRuntime, Arc<Probe>, Sender<CompletionEvent>, Instant) {
    let reply = reply_with_call(action, json!({"ref": "e1"}));
    started_with(action, Script::Queue(Mutex::new([reply].into())))
}

fn started_with(
    action: &str,
    script: Script,
) -> (TestRuntime, Arc<Probe>, Sender<CompletionEvent>, Instant) {
    let probe = Arc::new(Probe::default());
    let (sender, receiver) = channel();
    let executor = RecordingExecutor {
        probe: Arc::clone(&probe),
        async_actions: vec![action.to_string()],
    };
    let llm = FakeLlm {
        script,
        probe: Arc::clone(&probe),
    };
    let mut runtime = AgentRuntime::new(executor, llm, NullUi, receiver);
    runtime.approvals_mut().auto_allow = true;
    let now = Instant::now();
    runtime.start("SYSTEM", "task", now);
    runtime.tick(now);
    runtime.tick(now);
    assert!(runtime.state.awaiting_completion);
    (runtime, probe, sender, now)
}

#[test]
fn completion_waits_until_not_before() {
    let (mut rt, probe, sender, now) = started("click");
    let due = now + CLICK_WAIT;
    let observation = Observation::new("Hasil aksi click: clicked e1", due);
    sender
        .send(CompletionEvent::Observation(observation))
        .unwrap();
    rt.tick(now);
    let last = rt.state.messages.last().unwrap();
    assert_eq!(last["role"], "tool");
    assert_eq!(last["content"], "Hasil aksi click: clicked e1");
    assert_eq!(rt.state.pending_at, Some(due));
    assert_eq!(probe.executed_actions(), ["click"]);
    rt.tick(now);
    assert_eq!(probe.llm_start_count(), 1);
    rt.tick(due);
    assert_eq!(probe.llm_start_count(), 2);
}

#[test]
fn image_attachment_follows_tool_message() {
    let (mut rt, _probe, sender, now) = started("screenshot");
    let image = json!({"type": "image_url", "image_url": {"url": IMAGE_URL}});
    let observation = Observation::new("Screenshot", now).with_attachment(image);
    sender
        .send(CompletionEvent::Observation(observation))
        .unwrap();
    rt.tick(now);
    let count = rt.state.messages.len();
    let tool = &rt.state.messages[count - 2];
    let user = &rt.state.messages[count - 1];
    assert_eq!(tool["role"], "tool");
    assert_eq!(user["role"], "user");
    assert_eq!(user["content"][0]["image_url"]["url"], IMAGE_URL);
}

#[test]
fn completion_after_stop_is_ignored() {
    let (mut rt, _probe, sender, now) = started("click");
    rt.stop();
    let before = rt.state.messages.len();
    let observation = Observation::new("late", now);
    sender
        .send(CompletionEvent::Observation(observation))
        .unwrap();
    rt.tick(now);
    assert_eq!(rt.state.messages.len(), before);
    assert!(!rt.state.running);
}

#[test]
fn verified_observation_marks_the_run() {
    let (mut rt, _probe, sender, now) = started("assert");
    let observation = Observation::new("assert(“x”) = true", now).verified(true);
    sender
        .send(CompletionEvent::Observation(observation))
        .unwrap();
    rt.tick(now);
    assert!(rt.state.verified);
}

#[test]
fn page_mutating_actions_mark_state_changed() {
    let (rt, _probe, _sender, _now) = started("click");
    assert!(rt.state.state_changed);
    let (rt, _probe, _sender, _now) = started("scroll");
    assert!(!rt.state.state_changed);
}

#[test]
fn text_json_action_observation_is_a_user_message() {
    let reply = text_reply("{\"action\":\"click\",\"ref\":\"e1\"}");
    let (mut rt, _probe, sender, now) = started_with("click", Script::Repeat(reply));
    let observation = Observation::new("Hasil aksi click: clicked e1", now);
    sender
        .send(CompletionEvent::Observation(observation))
        .unwrap();
    rt.tick(now);
    assert_eq!(rt.state.messages.last().unwrap()["role"], "user");
}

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
    assert!(context.starts_with("<untrusted_page>\nKonteks live [t1]"));
}
