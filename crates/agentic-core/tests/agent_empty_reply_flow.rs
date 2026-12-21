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
    ActionExecutor, AgentRuntime, EMPTY_FALLBACK_LOG, EMPTY_NO_FALLBACK_STATUS, LlmPort,
    REPETITION_TRIMMED_LOG, ReplyResult, ReplySlot, fill_slot,
};
use recording_ui::RecordingUi;
use replies::{MODEL_LABEL, reply_with_calls, text_reply};
use scripted::{OkExecutor, scripted};
use serde_json::Value;

const TASK: &str = "isi formulir";
const DRIVE_TICKS: u32 = 8;
const REPEATED_PHRASE: &str =
    "Saya akan mengklik tombol simpan sekarang juga agar perubahan tersimpan aman. ";
const PHRASE_REPEATS: usize = 20;
const TICK_INTERVAL: Duration = Duration::from_secs(10);
const FALLBACK_LABEL: &str = "Cadangan";

#[derive(Clone, Default)]
struct FallbackLlm(Arc<Mutex<VecDeque<ReplyResult>>>);

impl LlmPort for FallbackLlm {
    fn start(&self, _messages: Vec<Value>, sink: ReplySlot) {
        if let Some(result) = self.0.lock().unwrap().pop_front() {
            fill_slot(&sink, result);
        }
    }

    fn has_fallback(&self, skip: &[String]) -> bool {
        !skip.iter().any(|label| label == FALLBACK_LABEL)
    }
}

fn drive<E, L>(rt: &mut AgentRuntime<E, L, RecordingUi>, now: Instant)
where
    E: ActionExecutor,
    L: LlmPort,
{
    let mut now = now;
    for _ in 0..DRIVE_TICKS {
        now += TICK_INTERVAL;
        rt.tick(now);
    }
}

#[test]
fn empty_replies_without_fallback_stop_with_a_clear_status() {
    let (mut rt, ui) = scripted(vec![Ok(text_reply("")), Ok(text_reply(""))]);
    let now = Instant::now();
    rt.chat("", TASK, now);
    drive(&mut rt, now);
    assert!(!rt.state.running);
    assert_eq!(rt.state.status_text, EMPTY_NO_FALLBACK_STATUS);
    assert_eq!(rt.state.bad_models, vec![MODEL_LABEL.to_string()]);
    assert!(
        ui.lines()
            .iter()
            .any(|line| line.contains(EMPTY_NO_FALLBACK_STATUS))
    );
}

#[test]
fn empty_replies_with_fallback_switch_model_and_keep_running() {
    let llm = FallbackLlm::default();
    llm.0.lock().unwrap().extend([
        Ok(text_reply("")),
        Ok(text_reply("")),
        Ok(reply_with_calls(&["scroll"])),
    ]);
    let ui = RecordingUi::default();
    let (_sender, receiver) = channel();
    let mut rt = AgentRuntime::new(OkExecutor, llm.clone(), ui.clone(), receiver);
    let now = Instant::now();
    rt.chat("", TASK, now);
    drive(&mut rt, now);
    assert!(rt.state.running);
    assert_eq!(rt.state.bad_models, vec![MODEL_LABEL.to_string()]);
    assert_eq!(rt.state.preferred_model.as_deref(), Some(MODEL_LABEL));
    assert!(llm.0.lock().unwrap().is_empty());
    assert!(ui.lines().iter().any(|line| line == EMPTY_FALLBACK_LOG));
}

#[test]
fn repeated_reply_text_is_trimmed_and_logged() {
    let reply = agentic_core::llm::ChatReply {
        content: REPEATED_PHRASE.repeat(PHRASE_REPEATS),
        ..reply_with_calls(&["scroll"])
    };
    let (mut rt, ui) = scripted(vec![Ok(reply)]);
    let now = Instant::now();
    rt.chat("", TASK, now);
    drive(&mut rt, now);
    assert!(ui.lines().iter().any(|line| line == REPETITION_TRIMMED_LOG));
    let stored = rt
        .state
        .messages
        .iter()
        .find(|message| message["role"] == "assistant")
        .unwrap();
    assert_eq!(stored["content"], REPEATED_PHRASE.trim_end());
}
