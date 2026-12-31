#![allow(dead_code)]

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use agentic_core::agent::{ActionExecutor, ActionOutcome, LlmPort, ReplySlot, fill_slot};
use agentic_core::llm::ChatReply;
use serde_json::Value;

const DONE_ACTION: &str = "done";

#[derive(Default)]
pub struct Probe {
    executed: Mutex<Vec<String>>,
    llm_starts: AtomicUsize,
    plan_mode_enabled: AtomicBool,
}

impl Probe {
    pub fn executed_actions(&self) -> Vec<String> {
        self.executed.lock().unwrap().clone()
    }

    pub fn llm_plan_mode(&self) -> bool {
        self.plan_mode_enabled.load(Ordering::SeqCst)
    }

    pub fn llm_start_count(&self) -> usize {
        self.llm_starts.load(Ordering::SeqCst)
    }
}

pub enum Script {
    Queue(Mutex<VecDeque<ChatReply>>),
    Repeat(ChatReply),
    Hang,
}

pub struct FakeLlm {
    pub script: Script,
    pub probe: Arc<Probe>,
}

impl LlmPort for FakeLlm {
    fn set_plan_mode(&self, enabled: bool) {
        self.probe
            .plan_mode_enabled
            .store(enabled, Ordering::SeqCst);
    }

    fn start(&self, _messages: Vec<Value>, sink: ReplySlot) {
        self.probe.llm_starts.fetch_add(1, Ordering::SeqCst);
        let next = match &self.script {
            Script::Queue(replies) => replies.lock().unwrap().pop_front(),
            Script::Repeat(reply) => Some(reply.clone()),
            Script::Hang => None,
        };
        if let Some(reply) = next {
            fill_slot(&sink, Ok(reply));
        }
    }
}

pub struct RecordingExecutor {
    pub probe: Arc<Probe>,
    pub async_actions: Vec<String>,
}

impl ActionExecutor for RecordingExecutor {
    fn execute(&mut self, action: &Value) -> ActionOutcome {
        let name = action["action"].as_str().unwrap_or_default().to_string();
        self.probe.executed.lock().unwrap().push(name.clone());
        if name == DONE_ACTION {
            return ActionOutcome::Done {
                summary: action["summary"].as_str().unwrap_or_default().into(),
            };
        }
        if self.async_actions.contains(&name) {
            return ActionOutcome::Async;
        }
        ActionOutcome::Continue {
            observation: format!("{name} ok"),
        }
    }
}
