use std::sync::Arc;

use super::delivery::DeliveryPort;
use super::execute::{
    JobPorts, JobReport, ScheduledJobExecutor, ScriptJobRunner, SkillReplayPort, StepFallback,
    execute_job,
};
use super::job::{DeliveryTarget, JobKind, ScheduledJob};
use crate::agent::SCRIPT_LANGUAGES;
use crate::agent::script_host::{DenyApprover, FileToolHost};
use crate::approval::{Approvals, Grants};
use crate::code::{CancelFlag, SCRIPT_DEFAULT_TIMEOUT};
use crate::files::FileTools;
use crate::script_rpc::{Dispatcher, ScriptLauncher, ScriptRun, run_script_session};
use crate::skills::{RecordedEvent, Recording, SkillLibrary};

pub const UNSUPPORTED_LANGUAGE_ERROR: &str = "Scheduled script language must be python or sh.";
pub const SKILL_MISSING_ERROR: &str = "Scheduled skill is not installed: ";
const REPLAY_UNAVAILABLE_ERROR: &str = "Headless skill replay is not available.";

pub struct ProductionJobExecutor {
    launcher: Arc<dyn ScriptLauncher>,
    files: FileTools,
    approvals: Approvals,
    library: SkillLibrary,
    delivery: Arc<dyn DeliveryPort>,
    default_target: Option<DeliveryTarget>,
}

impl ProductionJobExecutor {
    pub fn new(
        launcher: Arc<dyn ScriptLauncher>,
        files: FileTools,
        approvals: Approvals,
        library: SkillLibrary,
        delivery: Arc<dyn DeliveryPort>,
    ) -> Self {
        Self {
            launcher,
            files,
            approvals,
            library,
            delivery,
            default_target: None,
        }
    }

    pub fn with_default_target(mut self, target: DeliveryTarget) -> Self {
        self.default_target = Some(target);
        self
    }

    fn run_scripted(&self, job: &ScheduledJob) -> JobReport {
        let mut scripts = SandboxScripts { executor: self };
        let mut unavailable = HeadlessReplay;
        let mut fallback = HeadlessFallback;
        let mut ports = JobPorts {
            scripts: &mut scripts,
            replay: &mut unavailable,
            fallback: &mut fallback,
            delivery: self.delivery.as_ref(),
        };
        execute_job(&self.with_target(job), &mut ports)
    }

    fn hand_skill_to_agent(&self, job: &ScheduledJob) -> JobReport {
        if self.library.find(&job.payload).is_none() {
            return JobReport {
                error: Some(format!("{SKILL_MISSING_ERROR}{}", job.payload)),
                ..JobReport::default()
            };
        }
        JobReport {
            needs_agent: true,
            ..JobReport::default()
        }
    }

    fn with_target(&self, job: &ScheduledJob) -> ScheduledJob {
        let mut job = job.clone();
        if job.delivery.is_none() {
            job.delivery = self.default_target.clone();
        }
        job
    }
}

impl ScheduledJobExecutor for ProductionJobExecutor {
    fn execute(&self, job: &ScheduledJob) -> JobReport {
        match job.kind {
            JobKind::Skill => self.hand_skill_to_agent(job),
            _ => self.run_scripted(job),
        }
    }
}

struct SandboxScripts<'a> {
    executor: &'a ProductionJobExecutor,
}

impl ScriptJobRunner for SandboxScripts<'_> {
    fn run(&mut self, language: &str, source: &str) -> ScriptRun {
        if !SCRIPT_LANGUAGES.contains(&language) {
            return failed_run(UNSUPPORTED_LANGUAGE_ERROR);
        }
        let executor = self.executor;
        let cancel = CancelFlag::default();
        let mut process = executor.launcher.launch(
            executor.files.workspace.clone(),
            SCRIPT_DEFAULT_TIMEOUT,
            &cancel,
        );
        let mut dispatcher = Dispatcher::new(
            FileToolHost::new(executor.files.clone()),
            DenyApprover,
            &executor.approvals,
            Grants::default(),
        );
        run_script_session(&mut process, &mut dispatcher, language, source)
    }
}

fn failed_run(error: &str) -> ScriptRun {
    ScriptRun {
        output: String::new(),
        calls: 0,
        error: Some(error.to_string()),
    }
}

struct HeadlessReplay;

impl SkillReplayPort for HeadlessReplay {
    fn load(&mut self, _skill: &str) -> Result<Recording, String> {
        Err(REPLAY_UNAVAILABLE_ERROR.into())
    }

    fn replay_step(&mut self, _step: &RecordedEvent) -> Result<(), String> {
        Err(REPLAY_UNAVAILABLE_ERROR.into())
    }

    fn collect_output(&mut self) -> String {
        String::new()
    }
}

struct HeadlessFallback;

impl StepFallback for HeadlessFallback {
    fn recover(&mut self, _step: &RecordedEvent, error: &str) -> Result<(), String> {
        Err(error.to_string())
    }
}
