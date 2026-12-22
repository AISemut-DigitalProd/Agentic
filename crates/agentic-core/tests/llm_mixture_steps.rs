#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;

use std::collections::VecDeque;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use agentic_core::agent::{
    ActionExecutor, ActionOutcome, AgentRuntime, LlmPort, ReplySlot, fill_slot,
};
use agentic_core::llm::{ChatReply, MixtureStage};
use recording_ui::RecordingUi;
use replies::{reply_with_calls, text_reply};
use serde_json::Value;

const TASK: &str = "task";
const SYSTEM_PROMPT: &str = "SYS";
const TICK_STEP: Duration = Duration::from_secs(10);
const TICKS: usize = 40;
const MERGED_TEXT: &str = "merged committee text";

struct OkExecutor;

impl ActionExecutor for OkExecutor {
    fn execute(&mut self, action: &Value) -> ActionOutcome {
        ActionOutcome::Continue {
            observation: format!("{} ok", action["action"].as_str().unwrap_or_default()),
        }
    }
}

#[derive(Clone, Default)]
struct CommitteeLlm {
    replies: Arc<Mutex<VecDeque<ChatReply>>>,
    stages: Arc<Mutex<Vec<MixtureStage>>>,
    starts: Arc<Mutex<Vec<Vec<Value>>>>,
    committee_available: bool,
}

impl LlmPort for CommitteeLlm {
    fn start(&self, messages: Vec<Value>, sink: ReplySlot) {
        self.starts.lock().unwrap().push(messages);
        if let Some(reply) = self.replies.lock().unwrap().pop_front() {
            fill_slot(&sink, Ok(reply));
        }
    }

    fn mixture(&self, stage: MixtureStage, _messages: Vec<Value>, sink: ReplySlot) -> bool {
        self.stages.lock().unwrap().push(stage);
        if !self.committee_available {
            return false;
        }
        fill_slot(&sink, Ok(text_reply(MERGED_TEXT)));
        true
    }
}

fn run(committee_available: bool, script: &[&[&str]]) -> (CommitteeLlm, bool) {
    let llm = CommitteeLlm {
        committee_available,
        ..Default::default()
    };
    llm.replies
        .lock()
        .unwrap()
        .extend(script.iter().map(|calls| reply_with_calls(calls)));
    let (_sender, receiver) = channel();
    let mut rt = AgentRuntime::new(OkExecutor, llm.clone(), RecordingUi::default(), receiver);
    let mut now = Instant::now();
    rt.start(SYSTEM_PROMPT, TASK, now);
    for _ in 0..TICKS {
        now += TICK_STEP;
        rt.tick(now);
    }
    (llm, rt.state.running)
}

fn contains_text(messages: &[Value], needle: &str) -> bool {
    messages.iter().any(|message| {
        message["content"]
            .as_str()
            .is_some_and(|text| text.contains(needle))
    })
}

#[test]
fn only_plan_and_verify_request_the_committee() {
    let script: &[&[&str]] = &[&["scroll"], &["scroll"], &["scroll"], &["done"], &["done"]];
    let (llm, running) = run(true, script);
    assert!(!running);
    assert_eq!(
        *llm.stages.lock().unwrap(),
        vec![MixtureStage::Plan, MixtureStage::Verify]
    );
    assert_eq!(llm.starts.lock().unwrap().len(), script.len());
}

#[test]
fn plan_committee_result_reaches_the_first_model_call() {
    let (llm, _) = run(true, &[&["scroll"], &["done"], &["done"]]);
    let starts = llm.starts.lock().unwrap();
    assert!(contains_text(
        &starts[0],
        MixtureStage::Plan.injection_header()
    ));
    assert!(contains_text(&starts[0], MERGED_TEXT));
}

#[test]
fn verify_committee_result_reaches_the_model_after_done() {
    let (llm, _) = run(true, &[&["scroll"], &["done"], &["done"]]);
    let starts = llm.starts.lock().unwrap();
    let after_done = starts.last().unwrap();
    assert!(contains_text(
        after_done,
        MixtureStage::Verify.injection_header()
    ));
}

#[test]
fn unavailable_committee_leaves_the_run_unchanged() {
    let (llm, running) = run(false, &[&["scroll"], &["done"]]);
    assert!(!running);
    let starts = llm.starts.lock().unwrap();
    assert_eq!(starts.len(), 2);
    assert!(!contains_text(
        &starts[0],
        MixtureStage::Plan.injection_header()
    ));
}
