#![allow(dead_code)]

use std::sync::{Arc, Mutex};

use agentic_core::agent::{LlmPort, ReplySlot};
use serde_json::Value;

#[derive(Clone, Default)]
pub struct HoldingLlm {
    pub slots: Arc<Mutex<Vec<ReplySlot>>>,
}

impl HoldingLlm {
    pub fn last_slot(&self) -> ReplySlot {
        self.slots.lock().unwrap().last().cloned().unwrap()
    }
}

impl LlmPort for HoldingLlm {
    fn start(&self, _messages: Vec<Value>, sink: ReplySlot) {
        self.slots.lock().unwrap().push(sink);
    }
}
