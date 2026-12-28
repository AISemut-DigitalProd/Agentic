use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use serde_json::{Value, json};

use super::completion::{ActionOutcome, CompletionEvent};
use super::script_approval::BridgeApprover;
use super::script_bridge::BridgeToolHost;
use crate::approval::{Approvals, Grants};
use crate::code::{CancelFlag, CodeOutcome, CodeTool};
use crate::files::FileTools;
use crate::script_rpc::{Dispatcher, ScriptLauncher, ScriptRun, run_script_session};

pub(super) struct ScriptJob {
    pub language: String,
    pub source: String,
    pub work_dir: PathBuf,
    pub timeout_secs: u64,
    pub files: FileTools,
    pub approvals: Approvals,
}

#[derive(Clone)]
pub struct ScriptRunner {
    launcher: Arc<dyn ScriptLauncher>,
    completions: Sender<CompletionEvent>,
    active: Arc<Mutex<CancelFlag>>,
}

impl ScriptRunner {
    pub fn new(launcher: Arc<dyn ScriptLauncher>, completions: Sender<CompletionEvent>) -> Self {
        Self {
            launcher,
            completions,
            active: Arc::default(),
        }
    }

    pub fn cancel_active(&self) {
        self.lock().cancel();
    }

    pub(super) fn spawn(&self, job: ScriptJob) -> ActionOutcome {
        let launcher = self.launcher.clone();
        let completions = self.completions.clone();
        let cancel = CancelFlag::default();
        *self.lock() = cancel.clone();
        thread::spawn(move || {
            let host = BridgeToolHost::new(job.files.clone(), completions.clone(), cancel.clone());
            let approver = BridgeApprover::new(completions.clone(), cancel.clone());
            let result = run_job(launcher.as_ref(), &job, host, approver, &cancel);
            let _ = completions.send(CompletionEvent::Code(CodeOutcome {
                tool: CodeTool::RunScript,
                result,
            }));
        });
        ActionOutcome::Async
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, CancelFlag> {
        self.active.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn run_job(
    launcher: &dyn ScriptLauncher,
    job: &ScriptJob,
    host: BridgeToolHost,
    approver: BridgeApprover,
    cancel: &CancelFlag,
) -> Value {
    let mut process = launcher.launch(job.work_dir.clone(), job.timeout_secs, cancel);
    let mut dispatcher = Dispatcher::new(host, approver, &job.approvals, Grants::default());
    let run = run_script_session(&mut process, &mut dispatcher, &job.language, &job.source);
    run_value(&run)
}

fn run_value(run: &ScriptRun) -> Value {
    json!({ "output": run.output, "calls": run.calls, "error": run.error })
}
