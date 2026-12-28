#![allow(dead_code)]

use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use agentic_core::agent::{AgentRuntime, CodeRunner};
use agentic_core::code::{CancelFlag, CodeJob, CodeSandbox};
use agentic_core::llm::ChatReply;
use serde_json::Value;

use super::file_support::FileSandbox;
use super::recording_ui::RecordingUi;
use super::stub_ports::{PageStub, QueueLlm, Runtime};

const POLL: Duration = Duration::from_millis(5);
const MAX_POLLS: usize = 400;

#[derive(Clone, Default)]
pub struct FakeSandbox {
    pub results: Arc<Mutex<Vec<Value>>>,
    pub jobs: Arc<Mutex<Vec<CodeJob>>>,
}

impl CodeSandbox for FakeSandbox {
    fn run(&self, job: &CodeJob, _cancel: &CancelFlag) -> Value {
        self.jobs.lock().unwrap().push(job.clone());
        self.results.lock().unwrap().remove(0)
    }
}

pub struct CodeRun {
    pub rt: Runtime,
    pub ui: RecordingUi,
    pub fake: FakeSandbox,
    pub files: FileSandbox,
}

pub fn start(replies: Vec<ChatReply>, results: Vec<Value>) -> CodeRun {
    let (sender, receiver) = channel();
    let llm = QueueLlm::default();
    llm.0.lock().unwrap().extend(replies);
    let ui = RecordingUi::default();
    let fake = FakeSandbox::default();
    fake.results.lock().unwrap().extend(results);
    let files = FileSandbox::new();
    let runner = CodeRunner::new(Arc::new(fake.clone()), sender);
    let mut rt = AgentRuntime::new(PageStub, llm, ui.clone(), receiver)
        .with_files(files.tools.clone())
        .with_code_runner(runner);
    rt.start("SYS", "task", Instant::now());
    CodeRun {
        rt,
        ui,
        fake,
        files,
    }
}

pub fn settle(rt: &mut Runtime, done: impl Fn(&Runtime) -> bool) {
    for _ in 0..MAX_POLLS {
        rt.tick(Instant::now());
        if done(rt) {
            return;
        }
        thread::sleep(POLL);
    }
}
