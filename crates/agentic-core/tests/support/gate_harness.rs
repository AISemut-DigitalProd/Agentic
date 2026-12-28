#![allow(dead_code)]

use std::collections::VecDeque;
use std::path::Path;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use agentic_core::agent::{
    ActionExecutor, ActionOutcome, AgentRuntime, LlmPort, PageView, ReplySlot, fill_slot,
};
use agentic_core::approval::Approvals;
use agentic_core::llm::ChatReply;
use agentic_core::settings::AppPaths;
use serde_json::Value;

use super::recording_ui::RecordingUi;

pub const PAGE_URL: &str = "https://example.test/form";
pub const PAGE_HOST: &str = "example.test";

#[derive(Clone)]
pub struct ViewExecutor {
    pub executed: Arc<Mutex<Vec<String>>>,
    pub view: Arc<Mutex<Option<PageView>>>,
}

impl Default for ViewExecutor {
    fn default() -> Self {
        let view = PageView {
            tab_id: 1,
            url: PAGE_URL.into(),
            host: PAGE_HOST.into(),
        };
        Self {
            executed: Arc::default(),
            view: Arc::new(Mutex::new(Some(view))),
        }
    }
}

impl ViewExecutor {
    pub fn names(&self) -> Vec<String> {
        self.executed.lock().unwrap().clone()
    }

    pub fn move_to(&self, url: &str) {
        if let Some(view) = self.view.lock().unwrap().as_mut() {
            view.url = url.to_string();
        }
    }
}

impl ActionExecutor for ViewExecutor {
    fn execute(&mut self, action: &Value) -> ActionOutcome {
        let name = action["action"].as_str().unwrap_or_default().to_string();
        self.executed.lock().unwrap().push(name.clone());
        ActionOutcome::Continue {
            observation: format!("{name} ok"),
        }
    }

    fn page_view(&self) -> Option<PageView> {
        self.view.lock().unwrap().clone()
    }
}

#[derive(Clone, Default)]
pub struct ScriptLlm(pub Arc<Mutex<VecDeque<ChatReply>>>);

impl LlmPort for ScriptLlm {
    fn start(&self, _messages: Vec<Value>, sink: ReplySlot) {
        if let Some(reply) = self.0.lock().unwrap().pop_front() {
            fill_slot(&sink, Ok(reply));
        }
    }
}

pub type GateRuntime = AgentRuntime<ViewExecutor, ScriptLlm, RecordingUi>;

pub struct Gate {
    pub rt: GateRuntime,
    pub executor: ViewExecutor,
    pub ui: RecordingUi,
    pub now: Instant,
}

pub fn gate_run(root: &Path, replies: Vec<ChatReply>) -> Gate {
    gate_run_with(root, replies, ViewExecutor::default())
}

pub fn gate_run_with(root: &Path, replies: Vec<ChatReply>, executor: ViewExecutor) -> Gate {
    let (ui, llm) = (RecordingUi::default(), ScriptLlm::default());
    llm.0.lock().unwrap().extend(replies);
    let (_sender, receiver) = channel();
    let approvals = Approvals::from_paths(&AppPaths::at(root), false);
    let mut rt =
        AgentRuntime::new(executor.clone(), llm, ui.clone(), receiver).with_approvals(approvals);
    let now = Instant::now();
    rt.start("SYS", "task", now);
    rt.tick(now);
    rt.tick(now);
    Gate {
        rt,
        executor,
        ui,
        now,
    }
}

pub fn tool_messages(rt: &GateRuntime) -> Vec<String> {
    rt.state
        .messages
        .iter()
        .filter(|m| m["role"] == "tool")
        .map(|m| m["content"].as_str().unwrap_or_default().to_string())
        .collect()
}
