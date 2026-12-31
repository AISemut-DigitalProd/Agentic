#![allow(dead_code)]

use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use agentic_core::agent::{AgentRuntime, LlmPort, ReplySlot};
use serde_json::Value;

use super::recording_ui::RecordingUi;
use super::stub_ports::PageStub;

pub type ReviewRuntime = AgentRuntime<PageStub, ReviewLlm, RecordingUi>;
pub type ReviewRequest = (Vec<Value>, ReplySlot);

#[derive(Clone, Default)]
pub struct ReviewLlm {
    pub requests: Arc<Mutex<Vec<ReviewRequest>>>,
    pub window_tokens: u32,
}

impl ReviewLlm {
    pub fn request_count(&self) -> usize {
        self.requests.lock().unwrap().len()
    }

    pub fn last_request(&self) -> ReviewRequest {
        self.requests.lock().unwrap().last().cloned().unwrap()
    }
}

impl LlmPort for ReviewLlm {
    fn context_window_tokens(&self) -> u32 {
        self.window_tokens
    }

    fn start(&self, _messages: Vec<Value>, _sink: ReplySlot) {}

    fn summarize(&self, messages: Vec<Value>, sink: ReplySlot) -> bool {
        self.requests.lock().unwrap().push((messages, sink));
        true
    }
}

pub fn started_runtime(
    configure: impl FnOnce(ReviewRuntime) -> ReviewRuntime,
) -> (ReviewRuntime, RecordingUi, ReviewLlm) {
    started_runtime_with_window(0, configure)
}

pub fn started_runtime_with_window(
    window_tokens: u32,
    configure: impl FnOnce(ReviewRuntime) -> ReviewRuntime,
) -> (ReviewRuntime, RecordingUi, ReviewLlm) {
    let ui = RecordingUi::default();
    let llm = ReviewLlm {
        window_tokens,
        ..ReviewLlm::default()
    };
    let (_sender, receiver) = channel();
    let mut rt = configure(AgentRuntime::new(
        PageStub,
        llm.clone(),
        ui.clone(),
        receiver,
    ));
    rt.start("SYS", "task", Instant::now());
    (rt, ui, llm)
}

pub fn tick_at_step(rt: &mut ReviewRuntime, step: u32) {
    rt.state.step = step;
    rt.tick(Instant::now());
}
