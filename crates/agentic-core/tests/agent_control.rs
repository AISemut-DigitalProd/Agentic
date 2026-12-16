#[path = "support/holding_llm.rs"]
mod holding_llm;
#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;

use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use agentic_core::agent::{
    ActionExecutor, ActionOutcome, AgentRuntime, PAUSED_LOG, Question, RESUMED_LOG, STOPPED_LOG,
    fill_slot,
};
use holding_llm::HoldingLlm;
use recording_ui::RecordingUi;
use replies::{reply_with_call, text_reply};
use serde_json::{Value, json};

const SETTLE: Duration = Duration::from_millis(2500);

#[derive(Clone, Default)]
struct WaitingExecutor {
    executed: Arc<Mutex<Vec<String>>>,
}

impl ActionExecutor for WaitingExecutor {
    fn execute(&mut self, action: &Value) -> ActionOutcome {
        let name = action["action"].as_str().unwrap_or_default().to_string();
        self.executed.lock().unwrap().push(name.clone());
        ActionOutcome::Wait {
            observation: format!("{name} ok"),
            delay: SETTLE,
        }
    }
}

type Runtime = AgentRuntime<WaitingExecutor, HoldingLlm, RecordingUi>;

fn build() -> (Runtime, WaitingExecutor, HoldingLlm, RecordingUi) {
    let (executor, llm, ui) = (
        WaitingExecutor::default(),
        HoldingLlm::default(),
        RecordingUi::default(),
    );
    let (_sender, receiver) = channel();
    let mut runtime = AgentRuntime::new(executor.clone(), llm.clone(), ui.clone(), receiver);
    runtime.approvals_mut().auto_allow = true;
    (runtime, executor, llm, ui)
}

#[test]
fn pause_then_resume_schedules_next_step() {
    let (mut rt, _, _, ui) = build();
    let now = Instant::now();
    rt.chat("SYS", "task", now);
    rt.pause();
    assert!(rt.state.paused && !rt.state.running);
    let later = now + SETTLE;
    rt.resume(later);
    assert_eq!(ui.lines(), ["▶ task", PAUSED_LOG, RESUMED_LOG]);
    assert_eq!(rt.state.pending_at, Some(later));
    assert!(rt.state.running && !rt.state.paused);
}

#[test]
fn chat_answers_pending_question() {
    let (mut rt, _, _, _) = build();
    rt.chat("SYS", "task", Instant::now());
    rt.state.running = false;
    rt.state.question = Question::from_action(&json!({"question": "Which one?"}));
    rt.chat("SYS", "ok", Instant::now());
    assert_eq!(
        rt.state.messages.last().unwrap()["content"],
        "User answer: ok"
    );
    assert!(rt.state.question.is_none());
    assert!(rt.state.running);
}

#[test]
fn blank_chat_is_ignored() {
    let (mut rt, _, _, ui) = build();
    rt.chat("SYS", "   ", Instant::now());
    assert!(!rt.state.running);
    assert!(ui.lines().is_empty());
}

#[test]
fn reply_after_stop_is_dropped() {
    let (mut rt, executor, llm, ui) = build();
    let now = Instant::now();
    rt.chat("SYS", "task", now);
    rt.tick(now);
    let old_slot = llm.last_slot();
    rt.stop();
    fill_slot(
        &old_slot,
        Ok(reply_with_call("navigate", json!({"url": "https://e.dev"}))),
    );
    rt.tick(now + SETTLE);
    rt.stop();
    assert!(executor.executed.lock().unwrap().is_empty());
    assert_eq!(ui.lines().iter().filter(|l| *l == STOPPED_LOG).count(), 1);
    assert!(!rt.state.llm_in_flight);
}

#[test]
fn navigate_wait_outcome_delays_next_step_by_delay() {
    let (mut rt, executor, llm, _) = build();
    let now = Instant::now();
    rt.chat("SYS", "open", now);
    rt.tick(now);
    fill_slot(
        &llm.last_slot(),
        Ok(reply_with_call("navigate", json!({"url": "https://e.dev"}))),
    );
    rt.tick(now);
    assert_eq!(*executor.executed.lock().unwrap(), ["navigate"]);
    assert_eq!(rt.state.pending_at, Some(now + SETTLE));
}

#[test]
fn hydrate_payload_reports_status_and_flags() {
    let (mut rt, _, _, _) = build();
    rt.chat("SYS", "task", Instant::now());
    let payload = rt.hydrate_payload();
    assert_eq!(payload["status"], "Running");
    assert_eq!(payload["running"], true);
    assert_eq!(payload["cycle"], 1);
    assert!(payload["pending"].is_null());
}

#[test]
fn json_text_reply_also_waits_before_next_step() {
    let (mut rt, executor, llm, _) = build();
    let now = Instant::now();
    rt.chat("SYS", "open", now);
    rt.tick(now);
    fill_slot(
        &llm.last_slot(),
        Ok(text_reply(
            "{\"action\":\"navigate\",\"url\":\"https://e.dev\"}",
        )),
    );
    rt.tick(now);
    assert_eq!(*executor.executed.lock().unwrap(), ["navigate"]);
    assert_eq!(rt.state.pending_at, Some(now + SETTLE));
}
