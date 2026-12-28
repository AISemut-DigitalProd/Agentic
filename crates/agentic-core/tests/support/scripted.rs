#![allow(dead_code)]

use std::collections::VecDeque;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use agentic_core::agent::{
    ActionExecutor, ActionOutcome, AgentRuntime, LlmPort, ReplyResult, ReplySlot, fill_slot,
};
use agentic_core::llm::{ChatReply, ToolCall};
use serde_json::{Value, json};

use super::recording_ui::RecordingUi;

pub struct OkExecutor;

impl ActionExecutor for OkExecutor {
    fn execute(&mut self, action: &Value) -> ActionOutcome {
        ActionOutcome::Continue {
            observation: format!("{} ok", action["action"].as_str().unwrap_or_default()),
        }
    }
}

#[derive(Clone, Default)]
pub struct ScriptLlm(pub Arc<Mutex<VecDeque<ReplyResult>>>);

impl LlmPort for ScriptLlm {
    fn start(&self, _messages: Vec<Value>, sink: ReplySlot) {
        if let Some(result) = self.0.lock().unwrap().pop_front() {
            fill_slot(&sink, result);
        }
    }
}

pub type Scripted = AgentRuntime<OkExecutor, ScriptLlm, RecordingUi>;

pub fn scripted(results: Vec<ReplyResult>) -> (Scripted, RecordingUi) {
    let (llm, ui) = (ScriptLlm::default(), RecordingUi::default());
    llm.0.lock().unwrap().extend(results);
    let (_sender, receiver) = channel();
    (AgentRuntime::new(OkExecutor, llm, ui.clone(), receiver), ui)
}

pub fn call(name: &str, arguments: Value) -> ReplyResult {
    Ok(ChatReply {
        tool_calls: vec![ToolCall {
            id: format!("call_{name}_{arguments}"),
            name: name.into(),
            arguments,
        }],
        used_native_tools: true,
        ..Default::default()
    })
}

pub fn scroll(dy: i64) -> ReplyResult {
    call("scroll", json!({"dy": dy}))
}

pub fn drive(rt: &mut Scripted, start: Instant, ticks: u32) -> Instant {
    let mut now = start;
    for _ in 0..ticks {
        now += Duration::from_secs(10);
        rt.tick(now);
    }
    now
}
