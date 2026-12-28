use std::path::PathBuf;
use std::sync::Arc;

use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::parental::ParentalService;
use crate::settings::AgentSettings;
use crate::shell_hooks::ShellHooks;
use crate::write_approval::{PendingStore, WriteGateConfig, WriteOrigin};

pub struct WriteGate {
    pub config: WriteGateConfig,
    pub store: PendingStore,
}

pub struct HookSetup {
    pub hooks: ShellHooks,
    pub cwd: PathBuf,
}

#[derive(Default)]
pub(super) struct Safeguards {
    pub(super) write_gate: Option<WriteGate>,
    pub(super) hooks: Option<Arc<HookSetup>>,
    pub(super) background_writes: bool,
    pub(super) parental: Option<Arc<ParentalService>>,
}

impl Safeguards {
    pub(super) fn origin(&self) -> WriteOrigin {
        if self.background_writes {
            WriteOrigin::BackgroundReview
        } else {
            WriteOrigin::Foreground
        }
    }

    pub(super) fn apply_settings(&mut self, settings: &AgentSettings) {
        if let Some(gate) = self.write_gate.as_mut() {
            gate.config = WriteGateConfig::from_settings(settings);
        }
    }
}

impl WriteGateConfig {
    pub fn from_settings(settings: &AgentSettings) -> Self {
        Self {
            memory: settings.agent_memory_write_approval,
            skills: settings.agent_skill_write_approval,
        }
    }
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn with_write_gate(mut self, gate: WriteGate) -> Self {
        self.safeguards.write_gate = Some(gate);
        self
    }

    pub fn with_parental(mut self, service: Arc<ParentalService>) -> Self {
        self.safeguards.parental = Some(service);
        self
    }

    pub fn with_shell_hooks(mut self, setup: HookSetup) -> Self {
        self.safeguards.hooks = Some(Arc::new(setup));
        self
    }
}
