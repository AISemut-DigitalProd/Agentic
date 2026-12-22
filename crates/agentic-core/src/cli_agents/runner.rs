use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

use super::exec::execute_cli;
use super::idle::{CLI_IDLE_TIMEOUT, IdleHooks};
use super::meta::meta;
use super::registry::cli_config;
use super::watchdog::{CliNotice, WaitNotifier, done_notice, failed_notice};
use crate::agent::{CompletionEvent, Failure, Observation, ToolTrace};
use crate::safety::fence_untrusted_content;

pub const TOOL_NAME: &str = "ask_cli_agent";
const DISABLED_REPORT: &str = "is not enabled. Ask the user to enable it in Settings → AI & Models → CLI Agents, or answer without it.";

#[derive(Debug, Clone)]
pub struct CliAgentRunner {
    pub completions: Sender<CompletionEvent>,
    pub idle_timeout: Duration,
}

impl CliAgentRunner {
    pub fn new(completions: Sender<CompletionEvent>) -> Self {
        Self {
            completions,
            idle_timeout: CLI_IDLE_TIMEOUT,
        }
    }

    pub fn spawn(&self, id: String, prompt: String) {
        let runner = self.clone();
        run_in_background(move || runner.run(&id, &prompt));
    }

    pub fn run(&self, id: &str, prompt: &str) {
        let label = meta(id).map_or(id, |agent| agent.label);
        let result = self.execute(id, label, prompt);
        let notice = match &result {
            Ok(_) => done_notice(label),
            Err(error) => failed_notice(label, error),
        };
        let _ = self.completions.send(CompletionEvent::CliNotice(notice));
        let observation = cli_observation(label, result, Instant::now());
        let _ = self
            .completions
            .send(CompletionEvent::Observation(observation));
    }

    fn execute(&self, id: &str, label: &str, prompt: &str) -> Result<String, String> {
        if !cli_config(id).enabled {
            return Err(format!("{label} {DISABLED_REPORT}"));
        }
        let mut notifier = WaitNotifier::new(label);
        let mut on_chunk = |_| {};
        let mut on_wait = |idle: Duration| {
            if let Some(notice) = notifier.notice_for(idle) {
                self.send_notice(notice);
            }
        };
        let mut hooks = IdleHooks {
            on_chunk: &mut on_chunk,
            on_wait: &mut on_wait,
        };
        execute_cli(id, prompt, self.idle_timeout, &mut hooks).map_err(|error| error.message)
    }

    fn send_notice(&self, notice: CliNotice) {
        let _ = self.completions.send(CompletionEvent::CliNotice(notice));
    }
}

pub fn cli_observation(label: &str, result: Result<String, String>, now: Instant) -> Observation {
    match result {
        Ok(text) => Observation::new(
            format!(
                "{TOOL_NAME} '{label}':\n{}",
                fence_untrusted_content(TOOL_NAME, &text)
            ),
            now,
        )
        .traced(ToolTrace::Succeeded(TOOL_NAME.into())),
        Err(error) => {
            let report = format!("{TOOL_NAME} '{label}' error: {error}");
            let failure = Failure {
                key: TOOL_NAME.into(),
                detail: report.clone(),
            };
            Observation::new(report, now).failed(Some(failure))
        }
    }
}

fn run_in_background(job: impl FnOnce() + Send + 'static) {
    match tokio::runtime::Handle::try_current() {
        Ok(handle) => drop(handle.spawn_blocking(job)),
        Err(_) => drop(std::thread::spawn(job)),
    }
}
