use serde_json::Value;

use super::builtin_files::text;
use super::code_runner::CodeRunner;
use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::code::{
    CodeJob, CodeTool, PYTHON_DEFAULT_TIMEOUT, RUN_CODE_DEFAULT_TIMEOUT, RUN_CODE_MAX_TIMEOUT,
    RUST_DEFAULT_TIMEOUT,
};

pub const CODE_UNAVAILABLE: &str = "Code sandbox is not configured.";
pub const RUST_STARTED_LOG: &str = "Running a local Rust helper…";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn with_code_runner(mut self, runner: CodeRunner) -> Self {
        self.code = Some(runner);
        self
    }

    pub(super) fn run_code(&mut self, action: &Value) -> ActionOutcome {
        let timeout = action["timeout_secs"]
            .as_u64()
            .unwrap_or(RUN_CODE_DEFAULT_TIMEOUT)
            .clamp(1, RUN_CODE_MAX_TIMEOUT);
        let job = self.files.as_ref().map(|files| CodeJob::Python {
            work_dir: files.workspace.clone(),
            shared_dir: files.workspace.clone(),
            code: text(action, "code").to_string(),
            timeout_secs: timeout,
        });
        self.start_code(CodeTool::RunCode, job.ok_or(CODE_UNAVAILABLE.to_string()))
    }

    pub(super) fn execute_python(&mut self, action: &Value) -> ActionOutcome {
        let session = self.session_id();
        let job = match self.files.as_ref() {
            Some(files) => files.session_dir(&session).map(|work_dir| {
                files.helpers_dir();
                CodeJob::Python {
                    work_dir,
                    shared_dir: files.workspace.clone(),
                    code: text(action, "code").to_string(),
                    timeout_secs: action["timeout_secs"]
                        .as_u64()
                        .unwrap_or(PYTHON_DEFAULT_TIMEOUT),
                }
            }),
            None => Err(CODE_UNAVAILABLE.to_string()),
        };
        self.start_code(CodeTool::ExecutePython, job)
    }

    pub(super) fn execute_rust(&mut self, action: &Value) -> ActionOutcome {
        let job = CodeJob::Rust {
            code: text(action, "code").to_string(),
            input: text(action, "input").to_string(),
            timeout_secs: action["timeout_secs"]
                .as_u64()
                .unwrap_or(RUST_DEFAULT_TIMEOUT),
        };
        let outcome = self.start_code(CodeTool::ExecuteRust, Ok(job));
        if outcome == ActionOutcome::Async {
            self.ui.log(RUST_STARTED_LOG);
        }
        outcome
    }

    fn start_code(&mut self, tool: CodeTool, job: Result<CodeJob, String>) -> ActionOutcome {
        let runner = self.code.as_ref().ok_or(CODE_UNAVAILABLE.to_string());
        match job.and_then(|job| runner.map(|runner| (runner, job))) {
            Ok((runner, job)) => runner.spawn(tool, job),
            Err(error) => ActionOutcome::Continue {
                observation: format!("Error: {error}"),
            },
        }
    }
}
