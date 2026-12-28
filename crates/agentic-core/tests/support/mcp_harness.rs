#![allow(dead_code)]

use std::path::Path;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use agentic_core::agent::{ActionExecutor, ActionOutcome, AgentRuntime, McpRunner};
use agentic_core::llm::ChatReply;
use agentic_core::mcp::oauth::TokenStore;
use agentic_core::mcp::{InstallRequest, McpConfig, McpHub};
use agentic_core::settings::AppPaths;
use serde_json::{Value, json};

use super::fake_mcp::fake_server;
use super::recording_ui::RecordingUi;
use super::stub_ports::{PageStub, QueueLlm, Runtime, tool_contents};

const POLL: Duration = Duration::from_millis(10);
const MAX_POLLS: usize = 300;

#[derive(Clone, Default)]
pub struct RecordingExecutor(pub Arc<Mutex<Vec<Value>>>);

impl ActionExecutor for RecordingExecutor {
    fn execute(&mut self, action: &Value) -> ActionOutcome {
        self.0.lock().unwrap().push(action.clone());
        PageStub.execute(action)
    }
}

pub type McpRuntime = Runtime<RecordingExecutor>;

pub struct McpRun {
    pub rt: McpRuntime,
    pub ui: RecordingUi,
    pub executor: RecordingExecutor,
}

pub fn hub_with_fake(root: &Path) -> McpHub {
    let paths = AppPaths::at(root);
    let config = McpConfig::new(paths.mcp_file());
    let fake = fake_server("fake");
    let request = InstallRequest::from_action(&json!({
        "name": fake.name, "command": fake.command, "args": fake.args
    }));
    config.install(&request).unwrap();
    McpHub::new(config, TokenStore::new(paths))
}

pub fn start(hub: McpHub, replies: Vec<ChatReply>) -> McpRun {
    let (sender, receiver) = channel();
    let llm = QueueLlm::default();
    llm.0.lock().unwrap().extend(replies);
    let (ui, executor) = (RecordingUi::default(), RecordingExecutor::default());
    let runner = McpRunner {
        hub: Arc::new(hub),
        handle: tokio::runtime::Handle::current(),
        completions: sender,
    };
    let mut rt = AgentRuntime::new(executor.clone(), llm, ui.clone(), receiver).with_mcp(runner);
    let now = Instant::now();
    rt.start("SYS", "task", now);
    rt.tick(now);
    rt.tick(now);
    McpRun { rt, ui, executor }
}

pub async fn settle(rt: &mut McpRuntime, done: impl Fn(&McpRuntime) -> bool) {
    for _ in 0..MAX_POLLS {
        rt.tick(Instant::now());
        if done(rt) {
            return;
        }
        tokio::time::sleep(POLL).await;
    }
    panic!("runtime did not settle: {:?}", rt.state.messages);
}

pub fn tool_texts(rt: &McpRuntime) -> Vec<String> {
    tool_contents(rt)
}

pub fn has_tool_reply(rt: &McpRuntime) -> bool {
    !tool_texts(rt).is_empty()
}
