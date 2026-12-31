#[path = "support/file_support.rs"]
mod file_support;
#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/stub_ports.rs"]
mod stub_ports;

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use agentic_core::agent::{AgentRuntime, SCRIPT_UNAVAILABLE, ScriptRunner};
use agentic_core::code::CancelFlag;
use agentic_core::llm::ChatReply;
use agentic_core::safety::unfence;
use agentic_core::script_rpc::{ScriptLauncher, ScriptProcess};
use file_support::FileSandbox;
use recording_ui::RecordingUi;
use replies::{reply_with_call, text_reply};
use serde_json::{Value, json};
use stub_ports::{PageStub, QueueLlm, Runtime, tool_contents};

const POLL: Duration = Duration::from_millis(5);
const MAX_POLLS: usize = 400;
const SCRIPT_OUTPUT: &str = "scripted output";
const READ_ONLY_TOOL: &str = "list_dir";

struct ScriptedProcess {
    incoming: VecDeque<String>,
}

impl ScriptProcess for ScriptedProcess {
    fn spawn(&mut self, _language: &str, _source: &str) -> Result<(), String> {
        Ok(())
    }

    fn send_line(&mut self, _line: &str) -> Result<(), String> {
        Ok(())
    }

    fn recv_line(&mut self) -> Option<String> {
        self.incoming.pop_front()
    }

    fn finish(&mut self) -> String {
        SCRIPT_OUTPUT.to_string()
    }
}

struct ScriptedLauncher {
    requests: Vec<Value>,
    launched: Arc<Mutex<usize>>,
}

impl ScriptLauncher for ScriptedLauncher {
    fn launch(
        &self,
        _work_dir: PathBuf,
        _timeout_secs: u64,
        _cancel: &CancelFlag,
    ) -> Box<dyn ScriptProcess + Send> {
        *self.launched.lock().unwrap() += 1;
        Box::new(ScriptedProcess {
            incoming: self.requests.iter().map(Value::to_string).collect(),
        })
    }
}

fn start(
    replies: Vec<ChatReply>,
    requests: Vec<Value>,
    with_runner: bool,
) -> (Runtime, Arc<Mutex<usize>>) {
    let (sender, receiver) = channel();
    let llm = QueueLlm::default();
    llm.0.lock().unwrap().extend(replies);
    let launched = Arc::new(Mutex::new(0));
    let launcher = ScriptedLauncher {
        requests,
        launched: launched.clone(),
    };
    let mut rt = AgentRuntime::new(PageStub, llm, RecordingUi::default(), receiver)
        .with_files(FileSandbox::new().tools);
    if with_runner {
        rt = rt.with_script_runner(ScriptRunner::new(Arc::new(launcher), sender));
    }
    rt.start("SYS", "task", Instant::now());
    (rt, launched)
}

fn settle(rt: &mut Runtime, done: impl Fn(&Runtime) -> bool) {
    for _ in 0..MAX_POLLS {
        rt.tick(Instant::now());
        if done(rt) {
            return;
        }
        thread::sleep(POLL);
    }
}

fn script_call() -> ChatReply {
    reply_with_call("run_script", json!({ "code": "tool('list_dir')" }))
}

#[test]
fn run_script_waits_for_consent_then_reports_the_run() {
    let request = json!({"id": 1, "tool": READ_ONLY_TOOL, "args": {}});
    let (mut rt, launched) = start(
        vec![script_call(), text_reply("selesai")],
        vec![request],
        true,
    );
    settle(&mut rt, |rt| rt.state.pending_approval.is_some());
    assert_eq!(*launched.lock().unwrap(), 0);
    rt.allow_pending(false, Instant::now());
    settle(&mut rt, |rt| !tool_contents(rt).is_empty());
    let result: Value = serde_json::from_str(&unfence(&tool_contents(&rt)[0])).unwrap();
    assert_eq!(result["calls"], 1);
    assert_eq!(result["output"], SCRIPT_OUTPUT);
    assert_eq!(*launched.lock().unwrap(), 1);
}

#[test]
fn run_script_without_a_runner_reports_unavailable() {
    let (mut rt, _) = start(
        vec![script_call(), text_reply("selesai")],
        Vec::new(),
        false,
    );
    settle(&mut rt, |rt| rt.state.pending_approval.is_some());
    rt.allow_pending(false, Instant::now());
    settle(&mut rt, |rt| !tool_contents(rt).is_empty());
    assert!(tool_contents(&rt)[0].contains(SCRIPT_UNAVAILABLE));
}
