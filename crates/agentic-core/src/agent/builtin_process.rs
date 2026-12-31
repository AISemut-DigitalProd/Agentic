use serde_json::Value;

use super::builtin_files::text;
use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::background_process::{ProcessRegistry, ProcessReport, ProcessSummary};
use crate::code::MAX_SOURCE_BYTES;
use crate::safety::{fence_untrusted_content, redact_secrets};

pub const PROCESS_UNAVAILABLE: &str = "Background processes are not configured.";
pub const PROCESS_COMMAND_MISSING: &str = "command is required.";
pub const PROCESS_COMMAND_TOO_LARGE: &str = "Command is too large.";
pub const PROCESS_HANDLE_MISSING: &str = "handle is required.";
pub const PROCESS_NONE_RUNNING: &str = "No background processes in this run.";
pub const PROCESS_NO_NEW_OUTPUT: &str = "No new output.";
const PROCESS_OUTPUT_LABEL: &str = "shell_output";
const PROCESS_STARTED: &str = "Started background process {handle}. Read its new output with shell_output handle=\"{handle}\", stop it with shell_kill handle=\"{handle}\". It is killed automatically when this run ends.";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn with_process_registry(mut self, registry: ProcessRegistry) -> Self {
        self.processes = Some(registry);
        self
    }

    pub(super) fn shell_start(&mut self, action: &Value) -> ActionOutcome {
        let observation = self
            .process_start(text(action, "command"))
            .unwrap_or_else(|error| format!("Error: {error}"));
        ActionOutcome::Continue { observation }
    }

    pub(super) fn shell_output(&mut self, action: &Value) -> ActionOutcome {
        let handle = text(action, "handle");
        let observation = match handle.is_empty() {
            true => self.process_listing(),
            false => self.process_report(handle, ProcessRegistry::poll),
        };
        ActionOutcome::Continue {
            observation: observation.unwrap_or_else(|error| format!("Error: {error}")),
        }
    }

    pub(super) fn shell_kill(&mut self, action: &Value) -> ActionOutcome {
        let handle = text(action, "handle");
        let observation = match handle.is_empty() {
            true => Err(PROCESS_HANDLE_MISSING.to_string()),
            false => self.process_report(handle, ProcessRegistry::kill),
        };
        ActionOutcome::Continue {
            observation: observation.unwrap_or_else(|error| format!("Error: {error}")),
        }
    }

    pub(super) fn stop_background_processes(&self) {
        if let Some(processes) = &self.processes {
            processes.kill_all();
        }
    }

    pub(super) fn stop_idle_processes(&self) {
        if self.state.question.is_none() {
            self.stop_background_processes();
        }
    }

    fn process_start(&self, command: &str) -> Result<String, String> {
        let processes = self.processes.as_ref().ok_or(PROCESS_UNAVAILABLE)?;
        let files = self.files.as_ref().ok_or(PROCESS_UNAVAILABLE)?;
        if command.trim().is_empty() {
            return Err(PROCESS_COMMAND_MISSING.to_string());
        }
        if command.len() > MAX_SOURCE_BYTES {
            return Err(PROCESS_COMMAND_TOO_LARGE.to_string());
        }
        let handle = processes.start(command, files.workspace.clone())?;
        Ok(PROCESS_STARTED.replace("{handle}", &handle))
    }

    fn process_report(
        &self,
        handle: &str,
        fetch: fn(&ProcessRegistry, &str) -> Result<ProcessReport, String>,
    ) -> Result<String, String> {
        let processes = self.processes.as_ref().ok_or(PROCESS_UNAVAILABLE)?;
        fetch(processes, handle).map(|report| describe_report(&report))
    }

    fn process_listing(&self) -> Result<String, String> {
        let processes = self.processes.as_ref().ok_or(PROCESS_UNAVAILABLE)?;
        let summaries = processes.list();
        if summaries.is_empty() {
            return Ok(PROCESS_NONE_RUNNING.to_string());
        }
        Ok(summaries
            .iter()
            .map(describe_summary)
            .collect::<Vec<_>>()
            .join("\n"))
    }
}

fn describe_summary(summary: &ProcessSummary) -> String {
    format!(
        "{} [{}] {}",
        summary.handle,
        summary.status.describe(),
        redact_secrets(&summary.command)
    )
}

fn describe_report(report: &ProcessReport) -> String {
    let body = match report.output.is_empty() {
        true => PROCESS_NO_NEW_OUTPUT.to_string(),
        false => fence_untrusted_content(PROCESS_OUTPUT_LABEL, &redact_secrets(&report.output)),
    };
    format!("{}\n{body}", describe_summary(&report.summary))
}
