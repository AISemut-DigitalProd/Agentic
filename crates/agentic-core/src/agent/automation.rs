use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

use super::curator_hook::CuratorHook;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::curator::Curator;
use crate::estop::{EmergencyStop, PauseGate};
use crate::memory::FrozenMemory;
use crate::scheduler::{ClockPort, JobReport, ScheduledJob, ScheduledJobExecutor};

pub(super) struct JobOutcome {
    pub job: ScheduledJob,
    pub report: JobReport,
}

pub(super) struct Automation {
    pub curator: Option<CuratorHook>,
    pub gate: Option<PauseGate>,
    pub job_executor: Option<Arc<dyn ScheduledJobExecutor>>,
    pub job_sender: Sender<JobOutcome>,
    pub job_reports: Receiver<JobOutcome>,
    pub frozen_memory: Option<FrozenMemory>,
}

impl Default for Automation {
    fn default() -> Self {
        let (job_sender, job_reports) = channel();
        Self {
            curator: None,
            gate: None,
            job_executor: None,
            job_sender,
            job_reports,
            frozen_memory: None,
        }
    }
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn with_job_executor(mut self, executor: Arc<dyn ScheduledJobExecutor>) -> Self {
        self.automation.job_executor = Some(executor);
        self
    }

    pub fn with_curator(mut self, curator: Curator, clock: Arc<dyn ClockPort>) -> Self {
        self.automation.curator = Some(CuratorHook::new(curator, clock));
        self
    }

    pub fn with_estop(mut self, stop: EmergencyStop) -> Self {
        self.automation.gate = Some(PauseGate::new(stop));
        self
    }

    pub(super) fn begin_automation_run(&mut self) {
        self.automation.frozen_memory = self.memory.as_ref().map(FrozenMemory::capture);
        self.note_activity();
    }

    pub(super) fn frozen_memory_block(&self) -> String {
        self.automation
            .frozen_memory
            .as_ref()
            .map(|frozen| frozen.block().to_string())
            .unwrap_or_default()
    }
}
