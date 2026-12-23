use std::thread;

use serde_json::Value;

use super::automation::WatchOutcome;
use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::scheduler::ScheduledJob;
use crate::ui_text;
use crate::watch::{
    DEFAULT_WATCH_INTERVAL_SECS, WatchRequest, WatchService, WatchSpec, is_watch_job,
};

pub const WATCH_UNAVAILABLE: &str = "Page watching is not configured.";
pub const NO_WATCHES: &str = "No active page watches.";
const OP_ADD: &str = "add";
const OP_LIST: &str = "list";
const OP_STOP: &str = "stop";
const UNKNOWN_OP: &str = "Unknown watch op. Use add, list or stop.";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn with_watch(mut self, watch: WatchService) -> Self {
        self.watch = Some(watch);
        self
    }

    pub(super) fn watch_page(&mut self, action: &Value) -> ActionOutcome {
        let op = action["op"].as_str().unwrap_or(OP_ADD);
        let observation = match self.watch.as_ref() {
            Some(service) => watch_op(service, op, action),
            None => WATCH_UNAVAILABLE.to_string(),
        };
        self.ui
            .log(&ui_text::render(ui_text::WATCH_OP_LOG, &[("op", op)]));
        ActionOutcome::Continue { observation }
    }

    pub(super) fn collect_watch_results(&mut self) {
        while let Ok(outcome) = self.automation.watch_results.try_recv() {
            let line = match outcome.result {
                Ok(result) => ui_text::render(
                    ui_text::WATCH_CHECK_LOG,
                    &[("id", &outcome.id), ("value", &result.value)],
                ),
                Err(error) => ui_text::render(
                    ui_text::WATCH_CHECK_FAILED_LOG,
                    &[("id", &outcome.id), ("error", &error)],
                ),
            };
            self.ui.log(&line);
        }
    }

    pub(super) fn try_run_watch_job(&mut self, job: &ScheduledJob) -> bool {
        if !is_watch_job(job) {
            return false;
        }
        let Some(service) = self.watch.clone() else {
            return false;
        };
        let sender = self.automation.watch_sender.clone();
        let job = job.clone();
        thread::spawn(move || {
            let result = service.run_due(&job);
            let _ = sender.send(WatchOutcome { id: job.id, result });
        });
        true
    }
}

fn watch_op(service: &WatchService, op: &str, action: &Value) -> String {
    match op {
        OP_ADD => add_watch(service, action),
        OP_LIST => list_watches(service),
        OP_STOP => stop_watch(service, action),
        _ => UNKNOWN_OP.to_string(),
    }
}

fn add_watch(service: &WatchService, action: &Value) -> String {
    let request = WatchRequest {
        url: text_arg(action, "url"),
        selector: action["selector"].as_str().map(str::to_string),
        mark: action["mark"].as_u64().and_then(|n| u32::try_from(n).ok()),
        condition: text_arg(action, "condition"),
        interval_secs: action["interval_secs"]
            .as_u64()
            .unwrap_or(DEFAULT_WATCH_INTERVAL_SECS),
    };
    match service.create(request) {
        Ok(spec) => format!("Watch {} created: {}", spec.id, describe(&spec)),
        Err(error) => format!("Failed to create watch: {error}"),
    }
}

fn list_watches(service: &WatchService) -> String {
    let specs = service.list();
    if specs.is_empty() {
        return NO_WATCHES.to_string();
    }
    specs
        .iter()
        .map(|spec| format!("[{}] {}", spec.id, describe(spec)))
        .collect::<Vec<_>>()
        .join("\n")
}

fn stop_watch(service: &WatchService, action: &Value) -> String {
    let id = text_arg(action, "id");
    match service.stop(&id) {
        Ok(()) => format!("Watch {id} stopped."),
        Err(error) => error,
    }
}

fn describe(spec: &WatchSpec) -> String {
    format!(
        "{} every {}s when {}",
        spec.url,
        spec.interval_secs,
        spec.condition.describe()
    )
}

fn text_arg(action: &Value, key: &str) -> String {
    action[key].as_str().unwrap_or_default().to_string()
}
