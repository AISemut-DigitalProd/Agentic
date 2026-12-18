use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use super::completion::{ActionOutcome, CompletionEvent};
use crate::code::{CancelFlag, CodeJob, CodeOutcome, CodeSandbox, CodeTool};

#[derive(Clone)]
pub struct CodeRunner {
    sandbox: Arc<dyn CodeSandbox>,
    completions: Sender<CompletionEvent>,
    active: Arc<Mutex<CancelFlag>>,
}

impl CodeRunner {
    pub fn new(sandbox: Arc<dyn CodeSandbox>, completions: Sender<CompletionEvent>) -> Self {
        Self {
            sandbox,
            completions,
            active: Arc::default(),
        }
    }

    pub fn cancel_active(&self) {
        self.lock().cancel();
    }

    pub(super) fn spawn(&self, tool: CodeTool, job: CodeJob) -> ActionOutcome {
        let sandbox = self.sandbox.clone();
        let completions = self.completions.clone();
        let cancel = CancelFlag::default();
        *self.lock() = cancel.clone();
        thread::spawn(move || {
            let result = sandbox.run(&job, &cancel);
            let _ = completions.send(CompletionEvent::Code(CodeOutcome { tool, result }));
        });
        ActionOutcome::Async
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, CancelFlag> {
        self.active.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
