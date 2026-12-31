#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/scripted.rs"]
mod scripted;

use std::collections::VecDeque;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use agentic_core::agent::{
    AgentRuntime, AgentState, LlmPort, ReplyEffect, ReplySlot, apply_reply, fill_slot,
};
use recording_ui::RecordingUi;
use replies::{MODEL_LABEL, reply_with_call, text_reply};
use scripted::OkExecutor;
use serde_json::{Value, json};

const LIMIT: u32 = 5;
const WRAP_UP_MARKER: &str = "Stop new discovery";
const FINAL_MARKER: &str = "This is your last call";
const TICK_SECS: u64 = 10;
const RETRY_AFTER_SECS: u64 = 45;
const OTHER_MODEL: &str = "Gemini";

#[derive(Clone, Default)]
struct RecordingLlm {
    seen: Arc<Mutex<Vec<Vec<Value>>>>,
    replies: Arc<Mutex<VecDeque<agentic_core::llm::ChatReply>>>,
}

impl LlmPort for RecordingLlm {
    fn start(&self, messages: Vec<Value>, sink: ReplySlot) {
        self.seen.lock().unwrap().push(messages);
        if let Some(reply) = self.replies.lock().unwrap().pop_front() {
            fill_slot(&sink, Ok(reply));
        }
    }
}

fn notices(messages: &[Value]) -> Vec<String> {
    messages
        .iter()
        .filter_map(|message| message["content"].as_str())
        .filter(|text| text.contains(WRAP_UP_MARKER) || text.contains(FINAL_MARKER))
        .map(str::to_string)
        .collect()
}

fn running_state() -> AgentState {
    AgentState {
        running: true,
        llm_in_flight: true,
        ..Default::default()
    }
}

#[test]
fn wrap_up_and_final_notices_arrive_at_the_right_steps_and_the_run_pauses() {
    let llm = RecordingLlm::default();
    llm.replies
        .lock()
        .unwrap()
        .extend((0..10).map(|_| reply_with_call("scroll", json!({"dy": 1}))));
    let (_sender, receiver) = channel();
    let ui = RecordingUi::default();
    let mut runtime = AgentRuntime::new(OkExecutor, llm.clone(), ui.clone(), receiver)
        .with_continuation(agentic_core::agent::Continuation {
            auto_continue: false,
            max_cycles: 0,
        });
    runtime.state.max_steps = LIMIT;
    let mut now = Instant::now();
    runtime.start("SYS", "task", now);
    for _ in 0..40 {
        now += Duration::from_secs(TICK_SECS);
        runtime.tick(now);
    }
    let seen = llm.seen.lock().unwrap();
    assert_eq!(seen.len(), LIMIT as usize + 1);
    assert!(notices(&seen[2]).is_empty());
    assert!(notices(&seen[3])[0].contains(WRAP_UP_MARKER));
    assert!(notices(&seen[LIMIT as usize])[0].contains(FINAL_MARKER));
    assert!(runtime.state.paused && !runtime.state.running);
    assert_eq!(
        ui.lines()
            .iter()
            .filter(|line| line.contains("Anggaran langkah") || line.contains("Step budget"))
            .count(),
        1
    );
}

#[test]
fn plain_prose_is_the_final_answer_without_any_fallback_log() {
    let mut state = running_state();
    let ui = RecordingUi::default();
    let effect = apply_reply(
        &mut state,
        Ok(text_reply("Selesai, 3 file diubah.")),
        Instant::now(),
        &ui,
    );
    assert_eq!(
        effect,
        ReplyEffect::ExecuteAction(json!({"action": "done", "summary": "Selesai, 3 file diubah."}))
    );
    assert!(ui.lines().iter().all(|line| !line.contains("treating")));
}

#[test]
fn json_action_in_text_is_still_an_action() {
    let mut state = running_state();
    let effect = apply_reply(
        &mut state,
        Ok(text_reply("Baik. {\"action\":\"todo\",\"op\":\"list\"}")),
        Instant::now(),
        &RecordingUi::default(),
    );
    assert_eq!(
        effect,
        ReplyEffect::ExecuteAction(json!({"action": "todo", "op": "list"}))
    );
}

#[test]
fn switching_models_logs_the_new_label_once() {
    let mut state = running_state();
    let ui = RecordingUi::default();
    state.preferred_model = Some(MODEL_LABEL.into());
    let mut reply = text_reply("halo");
    reply.model = OTHER_MODEL.into();
    apply_reply(&mut state, Ok(reply.clone()), Instant::now(), &ui);
    state.llm_in_flight = true;
    apply_reply(&mut state, Ok(reply), Instant::now(), &ui);
    let switches: Vec<String> = ui
        .lines()
        .into_iter()
        .filter(|line| line == &format!("Switching to model {OTHER_MODEL}"))
        .collect();
    assert_eq!(switches.len(), 1);
}

#[test]
fn rate_limit_waits_at_least_as_long_as_retry_after() {
    let mut state = running_state();
    let now = Instant::now();
    let effect = apply_reply(
        &mut state,
        Err("All models failed — Qwen: HTTP 429 rate limit, Retry-After: 45".into()),
        now,
        &RecordingUi::default(),
    );
    assert_eq!(effect, ReplyEffect::Scheduled);
    let wait = state.pending_at.unwrap() - now;
    assert!(wait >= Duration::from_secs(RETRY_AFTER_SECS));
}
