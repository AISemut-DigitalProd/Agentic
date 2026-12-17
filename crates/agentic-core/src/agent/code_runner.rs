use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::thread;

use super::completion::{ActionOutcome, CompletionEvent};
use crate::code::{CodeJob, CodeOutcome, CodeSandbox, CodeTool};

#[derive(Clone)]
pub struct CodeRunner {
    pub sandbox: Arc<dyn CodeSandbox>,
    pub completions: Sender<CompletionEvent>,
}

impl CodeRunner {
    pub(super) fn spawn(&self, tool: CodeTool, job: CodeJob) -> ActionOutcome {
        let sandbox = self.sandbox.clone();
        let completions = self.completions.clone();
        thread::spawn(move || {
            let result = sandbox.run(&job);
            let _ = completions.send(CompletionEvent::Code(CodeOutcome { tool, result }));
        });
        ActionOutcome::Async
    }
}
