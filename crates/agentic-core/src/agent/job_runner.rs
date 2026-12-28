use std::thread;
use std::time::Instant;

use super::automation::JobOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::run_origin::RunOrigin;
use super::runtime::AgentRuntime;
use crate::scheduler::ScheduledJob;
use crate::ui_text;

const SKILL_JOB_PROMPT: &str = "Run the saved skill \"{name}\" now. Load it with use_skill, carry out its steps, and report the result briefly.";
const NO_EXTRA_CONTEXT: &str = "";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn run_no_llm_job(&mut self, job: &ScheduledJob) {
        let Some(executor) = self.automation.job_executor.clone() else {
            self.ui.log(&ui_text::render(
                ui_text::SCHEDULE_NO_EXECUTOR_LOG,
                &[("id", &job.id)],
            ));
            return;
        };
        let sender = self.automation.job_sender.clone();
        let job = job.clone();
        thread::spawn(move || {
            let report = executor.execute(&job);
            let _ = sender.send(JobOutcome { job, report });
        });
    }

    pub(super) fn collect_job_reports(&mut self, now: Instant) {
        while let Ok(outcome) = self.automation.job_reports.try_recv() {
            self.finish_job(outcome, now);
        }
    }

    fn finish_job(&mut self, outcome: JobOutcome, now: Instant) {
        let JobOutcome { job, report } = outcome;
        if report.needs_agent {
            self.hand_job_to_agent(&job, now);
            return;
        }
        let values = [("id", job.id.as_str())];
        match &report.error {
            Some(error) => self.ui.log(&ui_text::render(
                ui_text::SCHEDULE_JOB_FAILED_LOG,
                &[("id", &job.id), ("error", error)],
            )),
            None => self
                .ui
                .log(&ui_text::render(ui_text::SCHEDULE_JOB_DONE_LOG, &values)),
        }
        if let Some(error) = &report.delivery_error {
            self.ui.log(&ui_text::render(
                ui_text::SCHEDULE_DELIVERY_FAILED_LOG,
                &[("id", &job.id), ("error", error)],
            ));
        }
    }

    fn hand_job_to_agent(&mut self, job: &ScheduledJob, now: Instant) {
        let values = [("id", job.id.as_str()), ("name", job.payload.as_str())];
        if self.state.running || self.awaits_reply() {
            self.ui
                .log(&ui_text::render(ui_text::SCHEDULE_SKILL_BUSY_LOG, &values));
            return;
        }
        self.ui
            .log(&ui_text::render(ui_text::SCHEDULE_SKILL_AGENT_LOG, &values));
        let task = ui_text::render(SKILL_JOB_PROMPT, &[("name", &job.payload)]);
        self.start_as(RunOrigin::Scheduled, NO_EXTRA_CONTEXT, &task, now);
    }
}
