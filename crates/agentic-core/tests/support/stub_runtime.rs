use std::collections::VecDeque;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use agentic_core::agent::{
    ActionExecutor, ActionOutcome, AgentRuntime, LlmPort, ReplySlot, fill_slot,
};
use agentic_core::llm::ChatReply;
use serde_json::Value;

use super::recording_ui::RecordingUi;

pub const DEFAULT_TASK: &str = "task";
pub const STOP_ACTION: &str = "stop_page";

pub struct PageStub;

impl ActionExecutor for PageStub {
    fn execute(&mut self, action: &Value) -> ActionOutcome {
        if action["action"] == STOP_ACTION {
            return ActionOutcome::Stop {
                reason: STOP_ACTION.into(),
            };
        }
        ActionOutcome::Continue {
            observation: format!("page {}", action["action"]),
        }
    }
}

#[derive(Clone, Default)]
pub struct QueueLlm(pub Arc<Mutex<VecDeque<ChatReply>>>);

impl LlmPort for QueueLlm {
    fn start(&self, _messages: Vec<Value>, sink: ReplySlot) {
        if let Some(reply) = self.0.lock().unwrap().pop_front() {
            fill_slot(&sink, Ok(reply));
        }
    }
}

pub type Runtime = AgentRuntime<PageStub, QueueLlm, RecordingUi>;

pub fn run_configured(
    replies: Vec<ChatReply>,
    ticks: usize,
    configure: impl FnOnce(Runtime) -> Runtime,
) -> (Runtime, RecordingUi, QueueLlm) {
    run_task(DEFAULT_TASK, replies, ticks, configure)
}

pub fn run_task(
    task: &str,
    replies: Vec<ChatReply>,
    ticks: usize,
    configure: impl FnOnce(Runtime) -> Runtime,
) -> (Runtime, RecordingUi, QueueLlm) {
    let (ui, llm) = (RecordingUi::default(), QueueLlm::default());
    llm.0.lock().unwrap().extend(replies);
    let (_sender, receiver) = channel();
    let mut rt = configure(AgentRuntime::new(
        PageStub,
        llm.clone(),
        ui.clone(),
        receiver,
    ));
    let now = Instant::now();
    rt.start("SYS", task, now);
    for _ in 0..ticks {
        rt.tick(now);
    }
    (rt, ui, llm)
}

pub fn tool_contents(rt: &Runtime) -> Vec<String> {
    rt.state
        .messages
        .iter()
        .filter(|m| m["role"] == "tool")
        .map(|m| m["content"].as_str().unwrap_or_default().to_string())
        .collect()
}
