#![allow(dead_code)]

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use agentic_core::agent::{
    ActionExecutor, ActionOutcome, AgentRuntime, CompletionEvent, Observation, ScriptRunner,
};
use agentic_core::approval::Approvals;
use agentic_core::code::CancelFlag;
use agentic_core::llm::ChatReply;
use agentic_core::script_rpc::{ScriptLauncher, ScriptProcess};
use agentic_core::settings::AppPaths;
use serde_json::{Value, json};

use super::file_support::FileSandbox;
use super::recording_ui::RecordingUi;
use super::replies::{reply_with_call, text_reply};
use super::stub_ports::QueueLlm;

pub const POLL: Duration = Duration::from_millis(5);
pub const MAX_POLLS: usize = 600;
pub const NAVIGATED: &str = "navigated to the page";
pub const EXTRACTED: &str = "extracted page text";
pub const PAGE_URL: &str = "https://example.com/page";

pub type Recorded = Arc<Mutex<Vec<String>>>;
pub type BridgeRuntime = AgentRuntime<FakeBrowser, QueueLlm, RecordingUi>;

pub struct FakeBrowser {
    completions: Sender<CompletionEvent>,
    executed: Recorded,
}

impl ActionExecutor for FakeBrowser {
    fn execute(&mut self, action: &Value) -> ActionOutcome {
        let name = action["action"].as_str().unwrap_or_default().to_string();
        self.executed.lock().unwrap().push(name.clone());
        match name.as_str() {
            "navigate" => ActionOutcome::Continue {
                observation: NAVIGATED.into(),
            },
            "web_extract" => {
                let observation = Observation::new(EXTRACTED, Instant::now());
                let _ = self
                    .completions
                    .send(CompletionEvent::Observation(observation));
                ActionOutcome::Async
            }
            _ => ActionOutcome::Continue {
                observation: "other".into(),
            },
        }
    }
}

struct RecordingProcess {
    incoming: VecDeque<String>,
    responses: Vec<String>,
}

impl ScriptProcess for RecordingProcess {
    fn spawn(&mut self, _language: &str, _source: &str) -> Result<(), String> {
        Ok(())
    }

    fn send_line(&mut self, line: &str) -> Result<(), String> {
        self.responses.push(line.to_string());
        Ok(())
    }

    fn recv_line(&mut self) -> Option<String> {
        self.incoming.pop_front()
    }

    fn finish(&mut self) -> String {
        self.responses.join("\n")
    }
}

struct RecordingLauncher {
    requests: Vec<Value>,
}

impl ScriptLauncher for RecordingLauncher {
    fn launch(
        &self,
        _work_dir: PathBuf,
        _timeout_secs: u64,
        _cancel: &CancelFlag,
    ) -> Box<dyn ScriptProcess + Send> {
        Box::new(RecordingProcess {
            incoming: self.requests.iter().map(Value::to_string).collect(),
            responses: Vec::new(),
        })
    }
}

pub fn start(requests: Vec<Value>, auto_allow: bool) -> (BridgeRuntime, Recorded) {
    let (sender, receiver) = channel();
    let llm = QueueLlm::default();
    llm.0.lock().unwrap().extend::<[ChatReply; 2]>([
        reply_with_call("run_script", json!({ "code": "tool('navigate')" })),
        text_reply("selesai"),
    ]);
    let executed: Recorded = Arc::default();
    let browser = FakeBrowser {
        completions: sender.clone(),
        executed: executed.clone(),
    };
    let root = tempfile::tempdir().unwrap();
    let approvals = Approvals::from_paths(&AppPaths::at(root.path()), auto_allow);
    let launcher = RecordingLauncher { requests };
    let mut rt = AgentRuntime::new(browser, llm, RecordingUi::default(), receiver)
        .with_files(FileSandbox::new().tools)
        .with_approvals(approvals)
        .with_script_runner(ScriptRunner::new(Arc::new(launcher), sender));
    rt.start("SYS", "task", Instant::now());
    (rt, executed)
}

pub fn settle(rt: &mut BridgeRuntime, done: impl Fn(&BridgeRuntime) -> bool) {
    for _ in 0..MAX_POLLS {
        rt.tick(Instant::now());
        if done(rt) {
            return;
        }
        thread::sleep(POLL);
    }
}
