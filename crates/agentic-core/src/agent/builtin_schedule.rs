use std::time::Instant;

use serde_json::Value;

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::run_origin::RunOrigin;
use super::runtime::AgentRuntime;
use crate::scheduler::Scheduler;
use crate::ui_text;

pub const SCHEDULE_CHECK_SECS: u64 = 15;
pub const SCHEDULER_UNAVAILABLE: &str = "Scheduler is not configured.";
pub const NO_SCHEDULES: &str = "No active schedules.";
const LIST_OP: &str = "list";
const NO_EXTRA_CONTEXT: &str = "";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn with_scheduler(mut self, scheduler: Scheduler) -> Self {
        self.scheduler = Some(scheduler);
        self
    }

    pub(super) fn schedule(&mut self, action: &Value) -> ActionOutcome {
        let op = action["op"].as_str().unwrap_or(LIST_OP);
        let observation = match self.scheduler.as_ref() {
            Some(scheduler) => schedule_op(scheduler, op, action),
            None => SCHEDULER_UNAVAILABLE.to_string(),
        };
        self.ui
            .log(&ui_text::render(ui_text::SCHEDULE_OP_LOG, &[("op", op)]));
        ActionOutcome::Continue { observation }
    }

    pub(super) fn run_due_schedule(&mut self, now: Instant) {
        if self.state.question.is_some() || self.state.pending_approval.is_some() {
            return;
        }
        let Some(scheduler) = self.scheduler.clone() else {
            return;
        };
        let unix_now = scheduler.now_unix();
        if unix_now.saturating_sub(self.last_schedule_check) < SCHEDULE_CHECK_SECS {
            return;
        }
        self.last_schedule_check = unix_now;
        let Some(job) = scheduler.pop_due() else {
            return;
        };
        self.ui.log(&ui_text::render(
            ui_text::SCHEDULE_RUN_LOG,
            &[("id", &job.id), ("prompt", &job.prompt)],
        ));
        if self.try_run_watch_job(&job) {
            return;
        }
        self.start_as(RunOrigin::Scheduled, NO_EXTRA_CONTEXT, &job.prompt, now);
    }
}

fn schedule_op(scheduler: &Scheduler, op: &str, action: &Value) -> String {
    match op {
        "add" => {
            let expr = action["expr"].as_str().unwrap_or_default();
            let prompt = action["prompt"].as_str().unwrap_or_default();
            match scheduler.add(expr, prompt) {
                Ok(job) => format!("Schedule {} created ({}): {}", job.id, job.expr, job.prompt),
                Err(error) => format!("Failed to create schedule: {error}"),
            }
        }
        "remove" => {
            let id = action["id"].as_str().unwrap_or_default();
            if scheduler.remove(id) {
                format!("Schedule {id} removed.")
            } else {
                format!("Schedule {id} not found.")
            }
        }
        _ => list_jobs(scheduler),
    }
}

fn list_jobs(scheduler: &Scheduler) -> String {
    let jobs = scheduler.list();
    if jobs.is_empty() {
        return NO_SCHEDULES.to_string();
    }
    jobs.iter()
        .map(|job| format!("[{}] {} — {}", job.id, job.expr, job.prompt))
        .collect::<Vec<_>>()
        .join("\n")
}
