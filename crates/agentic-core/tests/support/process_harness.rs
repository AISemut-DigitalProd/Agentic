#![allow(dead_code)]

use std::path::PathBuf;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use agentic_core::agent::AgentRuntime;
use agentic_core::approval::Approvals;
use agentic_core::background_process::{
    BackgroundProcess, ProcessLauncher, ProcessRegistry, ProcessState,
};
use agentic_core::llm::ChatReply;

use super::file_support::FileSandbox;
use super::recording_ui::RecordingUi;
use super::stub_ports::{PageStub, QueueLlm, Runtime};

const TICKS: usize = 12;

#[derive(Default)]
pub struct World {
    pub launched: Vec<String>,
    pub killed: usize,
    pub pending_output: String,
    pub exit: Option<Option<i32>>,
}

pub type SharedWorld = Arc<Mutex<World>>;

pub struct FakeLauncher(SharedWorld);

struct FakeProcess(SharedWorld);

impl ProcessLauncher for FakeLauncher {
    fn launch(
        &self,
        command: &str,
        _work_dir: PathBuf,
    ) -> Result<Box<dyn BackgroundProcess>, String> {
        self.0.lock().unwrap().launched.push(command.to_string());
        Ok(Box::new(FakeProcess(self.0.clone())))
    }
}

impl BackgroundProcess for FakeProcess {
    fn read_new_output(&mut self) -> String {
        std::mem::take(&mut self.0.lock().unwrap().pending_output)
    }

    fn state(&mut self) -> ProcessState {
        match self.0.lock().unwrap().exit {
            Some(code) => ProcessState::Exited(code),
            None => ProcessState::Running,
        }
    }

    fn kill(&mut self) {
        self.0.lock().unwrap().killed += 1;
    }
}

pub struct Session {
    pub rt: Runtime,
    pub world: SharedWorld,
    _files: FileSandbox,
}

pub fn session(replies: Vec<ChatReply>, approvals: Approvals, plan: bool) -> Session {
    let world = SharedWorld::default();
    let registry = ProcessRegistry::new(Arc::new(FakeLauncher(world.clone())));
    let files = FileSandbox::new();
    let llm = QueueLlm::default();
    llm.0.lock().unwrap().extend(replies);
    let (_sender, receiver) = channel();
    let mut rt = AgentRuntime::new(PageStub, llm, RecordingUi::default(), receiver)
        .with_files(files.tools.clone())
        .with_approvals(approvals)
        .with_process_registry(registry);
    rt.set_plan_mode(plan);
    rt.start("SYS", "task", Instant::now());
    Session {
        rt,
        world,
        _files: files,
    }
}

pub fn allowing() -> Approvals {
    Approvals {
        auto_allow: true,
        ..Approvals::default()
    }
}

pub fn run_ticks(session: &mut Session) {
    for _ in 0..TICKS {
        session.rt.tick(Instant::now());
    }
}
