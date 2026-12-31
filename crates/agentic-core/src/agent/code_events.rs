use std::time::Instant;

use serde_json::Value;

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::code::{
    CodeOutcome, CodeTool, MAX_PYTHON_RETRIES, python_failure_hint, run_code_output, succeeded,
};
use crate::safety::fence_untrusted_content;
use crate::ui_text;
pub use crate::ui_text::{PYTHON_ERROR_LOG, PYTHON_LIMIT_STATUS, PYTHON_SUCCESS_LOG, RUN_CODE_LOG};
const ERROR_STATUS: &str = "error";
const PYTHON_TOOL: &str = "execute_python";
const RUN_CODE_LABEL: &str = "run_code_output";
const PYTHON_LABEL: &str = "execute_python_output";
const RUST_LABEL: &str = "execute_rust_output";
const PYTHON_FAILED: &str = "execute_python failed";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn accept_code(&mut self, outcome: CodeOutcome, now: Instant) {
        if !self.state.running && !self.state.awaiting_completion {
            return;
        }
        self.state.awaiting_completion = false;
        let action_outcome = match outcome.tool {
            CodeTool::RunCode => self.run_code_done(&outcome.result),
            CodeTool::ExecutePython => self.python_done(&outcome.result),
            CodeTool::ExecuteRust => self.rust_done(&outcome.result),
            CodeTool::RunScript => self.script_done(&outcome.result),
        };
        self.apply_outcome(action_outcome, now);
    }

    fn run_code_done(&mut self, result: &Value) -> ActionOutcome {
        self.ui.log(RUN_CODE_LOG);
        let observation = match run_code_output(result) {
            Ok(output) => fence_untrusted_content(RUN_CODE_LABEL, &output),
            Err(error) => fence_untrusted_content(RUN_CODE_LABEL, &format!("Error: {error}")),
        };
        ActionOutcome::Continue { observation }
    }

    fn python_done(&mut self, result: &Value) -> ActionOutcome {
        if succeeded(result) {
            self.state.python_retries = 0;
            self.state.verified = true;
            self.note_tool_success(PYTHON_TOOL);
            self.ui.log(PYTHON_SUCCESS_LOG);
            return ActionOutcome::Continue {
                observation: fence_untrusted_content(PYTHON_LABEL, &result.to_string()),
            };
        }
        self.state.python_retries = self.state.python_retries.saturating_add(1);
        let stderr = result["stderr"]
            .as_str()
            .filter(|text| !text.trim().is_empty())
            .unwrap_or(PYTHON_FAILED);
        self.note_tool_failure(PYTHON_TOOL, stderr);
        let hint = python_failure_hint(result);
        self.ui
            .log(hint.map(|(line, _)| line).unwrap_or(PYTHON_ERROR_LOG));
        let mut observation = fence_untrusted_content(PYTHON_LABEL, &result.to_string());
        let limit_reached = self.state.python_retries >= MAX_PYTHON_RETRIES;
        if limit_reached {
            observation.push_str(&format!(
                "\n\nMAX_PYTHON_RETRIES ({MAX_PYTHON_RETRIES}) reached. Stop retrying this code and explain the blocker to the user."
            ));
        }
        if let Some((_, hint)) = hint {
            observation.push_str("\n\n");
            observation.push_str(hint);
        }
        if limit_reached {
            return ActionOutcome::Pause {
                observation,
                status: PYTHON_LIMIT_STATUS.to_string(),
            };
        }
        ActionOutcome::Continue { observation }
    }

    fn rust_done(&mut self, result: &Value) -> ActionOutcome {
        let status = result["status"].as_str().unwrap_or(ERROR_STATUS);
        self.ui.log(&ui_text::render(
            ui_text::RUST_HELPER_LOG,
            &[("status", status)],
        ));
        ActionOutcome::Continue {
            observation: fence_untrusted_content(RUST_LABEL, &result.to_string()),
        }
    }
}
