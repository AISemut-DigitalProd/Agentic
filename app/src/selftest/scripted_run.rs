use std::collections::VecDeque;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use agentic_core::agent::{AgentRuntime, AgentUi, LlmPort, ReplySlot, fill_slot};
use agentic_core::llm::{ChatReply, ToolCall};
use serde_json::Value;
use tauri::AppHandle;

use crate::agent_host::PageExecutor;

const SCRIPTED_MODEL: &str = "scripted";
const POINTER_MODE: &str = "on_action";
const TICK: Duration = Duration::from_millis(100);
const MAX_TICKS: u32 = 400;

#[derive(Clone, Default)]
pub struct ScriptedLlm(Arc<Mutex<VecDeque<ChatReply>>>);

impl LlmPort for ScriptedLlm {
    fn start(&self, _messages: Vec<Value>, sink: ReplySlot) {
        if let Some(reply) = self.0.lock().unwrap_or_else(|e| e.into_inner()).pop_front() {
            fill_slot(&sink, Ok(reply));
        }
    }
}

#[derive(Clone, Default)]
pub struct LogUi(Arc<Mutex<Vec<String>>>);

impl LogUi {
    pub fn lines(&self) -> Vec<String> {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

impl AgentUi for LogUi {
    fn log(&self, line: &str) {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(line.to_string());
    }

    fn status(&self, _text: &str) {}
}

pub type ScriptedRuntime = AgentRuntime<PageExecutor, ScriptedLlm, LogUi>;

pub fn tool_reply(index: usize, name: &str, arguments: Value) -> ChatReply {
    ChatReply {
        tool_calls: vec![ToolCall {
            id: format!("call_{index}"),
            name: name.to_string(),
            arguments,
        }],
        model: SCRIPTED_MODEL.into(),
        used_native_tools: true,
        ..Default::default()
    }
}

pub async fn run_script(app: &AppHandle, replies: Vec<ChatReply>) -> (ScriptedRuntime, LogUi) {
    let (sender, receiver) = channel();
    let executor = PageExecutor::new(app.clone(), sender, POINTER_MODE.into());
    let llm = ScriptedLlm::default();
    llm.0
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .extend(replies);
    let ui = LogUi::default();
    let mut runtime = AgentRuntime::new(executor, llm, ui.clone(), receiver);
    runtime.start("SYS", "isi form lalu verifikasi", Instant::now());
    for _ in 0..MAX_TICKS {
        runtime.tick(Instant::now());
        if runtime.state.pending_approval.is_some() {
            runtime.allow_pending(false, Instant::now());
        }
        if !runtime.state.running {
            break;
        }
        tokio::time::sleep(TICK).await;
    }
    (runtime, ui)
}
