use serde_json::Value;

use super::builtin_files::text;
use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use super::script_runner::{ScriptJob, ScriptRunner};
use crate::code::{MAX_SOURCE_BYTES, SCRIPT_DEFAULT_TIMEOUT, SCRIPT_MAX_TIMEOUT};
use crate::safety::fence_untrusted_content;

pub const SCRIPT_UNAVAILABLE: &str = "Script sandbox is not configured.";
pub const SCRIPT_TOO_LARGE: &str = "Script source is too large.";
pub const SCRIPT_LANGUAGE_UNSUPPORTED: &str = "language must be python or sh.";
pub const SCRIPT_LANGUAGES: [&str; 2] = ["python", "sh"];
const SCRIPT_DONE_LOG: &str = "Script finished.";
const SCRIPT_LABEL: &str = "run_script_output";
const DEFAULT_LANGUAGE: &str = "python";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn with_script_runner(mut self, runner: ScriptRunner) -> Self {
        self.script = Some(runner);
        self
    }

    pub(super) fn run_script(&mut self, action: &Value) -> ActionOutcome {
        match self.script_job(action) {
            Ok(job) => self.start_script(job),
            Err(error) => ActionOutcome::Continue {
                observation: format!("Error: {error}"),
            },
        }
    }

    pub(super) fn script_done(&mut self, result: &Value) -> ActionOutcome {
        self.ui.log(SCRIPT_DONE_LOG);
        ActionOutcome::Continue {
            observation: fence_untrusted_content(SCRIPT_LABEL, &result.to_string()),
        }
    }

    fn start_script(&self, job: ScriptJob) -> ActionOutcome {
        match &self.script {
            Some(runner) => runner.spawn(job),
            None => ActionOutcome::Continue {
                observation: format!("Error: {SCRIPT_UNAVAILABLE}"),
            },
        }
    }

    fn script_job(&self, action: &Value) -> Result<ScriptJob, String> {
        let files = self.files.clone().ok_or(SCRIPT_UNAVAILABLE)?;
        let language = action["language"].as_str().unwrap_or(DEFAULT_LANGUAGE);
        if !SCRIPT_LANGUAGES.contains(&language) {
            return Err(SCRIPT_LANGUAGE_UNSUPPORTED.to_string());
        }
        let source = text(action, "code");
        if source.len() > MAX_SOURCE_BYTES {
            return Err(SCRIPT_TOO_LARGE.to_string());
        }
        Ok(ScriptJob {
            language: language.to_string(),
            source: source.to_string(),
            work_dir: files.workspace.clone(),
            timeout_secs: action["timeout_secs"]
                .as_u64()
                .unwrap_or(SCRIPT_DEFAULT_TIMEOUT)
                .clamp(1, SCRIPT_MAX_TIMEOUT),
            files,
            approvals: self.approvals.clone(),
        })
    }
}
