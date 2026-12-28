#![allow(dead_code)]

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use agentic_core::agent::{
    ActionExecutor, ActionOutcome, AgentRuntime, LlmPort, ReplySlot, fill_slot,
};
use agentic_core::llm::ChatReply;
use serde_json::Value;

use super::recording_ui::RecordingUi;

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

pub type Runtime<E = PageStub> = AgentRuntime<E, QueueLlm, RecordingUi>;

pub fn tool_contents<E: ActionExecutor>(rt: &Runtime<E>) -> Vec<String> {
    rt.state
        .messages
        .iter()
        .filter(|m| m["role"] == "tool")
        .map(|m| m["content"].as_str().unwrap_or_default().to_string())
        .collect()
}
