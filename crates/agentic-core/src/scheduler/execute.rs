use super::delivery::DeliveryPort;
use super::job::{JobKind, ScheduledJob};
use crate::script_rpc::ScriptRun;
use crate::skills::{RecordedEvent, Recording};

pub const EMPTY_OUTPUT_NOTICE: &str = "(no output)";
pub const NOT_NO_LLM_ERROR: &str = "Job needs the agent, not the script runner.";
const FAILURE_PREFIX: &str = "Job failed";

pub trait ScriptJobRunner {
    fn run(&mut self, language: &str, source: &str) -> ScriptRun;
}

pub trait SkillReplayPort {
    fn load(&mut self, skill: &str) -> Result<Recording, String>;
    fn replay_step(&mut self, step: &RecordedEvent) -> Result<(), String>;
    fn collect_output(&mut self) -> String;
}

pub trait StepFallback {
    fn recover(&mut self, step: &RecordedEvent, error: &str) -> Result<(), String>;
}

pub struct JobPorts<'a> {
    pub scripts: &'a mut dyn ScriptJobRunner,
    pub replay: &'a mut dyn SkillReplayPort,
    pub fallback: &'a mut dyn StepFallback,
    pub delivery: &'a dyn DeliveryPort,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct JobReport {
    pub output: String,
    pub error: Option<String>,
    pub fallback_steps: usize,
    pub delivered: bool,
    pub delivery_error: Option<String>,
    pub needs_agent: bool,
}

pub trait ScheduledJobExecutor: Send + Sync {
    fn execute(&self, job: &ScheduledJob) -> JobReport;
}

pub fn execute_job(job: &ScheduledJob, ports: &mut JobPorts<'_>) -> JobReport {
    let mut report = match job.kind {
        JobKind::Script => run_script(job, ports.scripts),
        JobKind::Skill => replay_skill(job, ports.replay, ports.fallback),
        JobKind::Prompt => failed(NOT_NO_LLM_ERROR.to_string()),
    };
    deliver(job, ports.delivery, &mut report);
    report
}

fn run_script(job: &ScheduledJob, runner: &mut dyn ScriptJobRunner) -> JobReport {
    let run = runner.run(&job.language, &job.payload);
    JobReport {
        output: run.output,
        error: run.error,
        ..JobReport::default()
    }
}

fn replay_skill(
    job: &ScheduledJob,
    replay: &mut dyn SkillReplayPort,
    fallback: &mut dyn StepFallback,
) -> JobReport {
    let recording: Recording = match replay.load(&job.payload) {
        Ok(recording) => recording,
        Err(error) => return failed(error),
    };
    let mut fallback_steps = 0;
    for step in &recording.events {
        let Err(error) = replay.replay_step(step) else {
            continue;
        };
        if let Err(unrecovered) = fallback.recover(step, &error) {
            return JobReport {
                fallback_steps,
                ..failed(unrecovered)
            };
        }
        fallback_steps += 1;
    }
    JobReport {
        output: replay.collect_output(),
        fallback_steps,
        ..JobReport::default()
    }
}

fn deliver(job: &ScheduledJob, delivery: &dyn DeliveryPort, report: &mut JobReport) {
    let Some(target) = &job.delivery else {
        return;
    };
    match delivery.deliver(target, &message_for(report)) {
        Ok(()) => report.delivered = true,
        Err(error) => report.delivery_error = Some(error),
    }
}

fn message_for(report: &JobReport) -> String {
    if let Some(error) = &report.error {
        return format!("{FAILURE_PREFIX}: {error}");
    }
    if report.output.trim().is_empty() {
        return EMPTY_OUTPUT_NOTICE.to_string();
    }
    report.output.clone()
}

fn failed(error: String) -> JobReport {
    JobReport {
        error: Some(error),
        ..JobReport::default()
    }
}
