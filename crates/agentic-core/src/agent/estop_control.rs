use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::estop::{GateVerdict, StopState};
use crate::scheduler::{ClockPort, UtcClock};
use crate::ui_text;

pub const ESTOP_UNAVAILABLE: &str = "Emergency stop is not configured.";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn estop_engaged(&self) -> bool {
        self.automation
            .gate
            .as_ref()
            .is_some_and(|gate| gate.stop().is_engaged())
    }

    pub fn estop_state(&self) -> Option<StopState> {
        self.automation.gate.as_ref()?.stop().state()
    }

    pub fn engage_estop(&mut self, reason: &str) -> Result<(), String> {
        let gate = self.automation.gate.as_ref().ok_or(ESTOP_UNAVAILABLE)?;
        gate.stop().engage(reason, UtcClock.now_unix())?;
        if let Some(script) = &self.script {
            script.cancel_active();
        }
        self.stop();
        self.ui.log(ui_text::ESTOP_ON_LOG);
        Ok(())
    }

    pub fn release_estop(&mut self) -> Result<(), String> {
        let gate = self.automation.gate.as_ref().ok_or(ESTOP_UNAVAILABLE)?;
        gate.stop().disengage()?;
        self.ui.log(ui_text::ESTOP_OFF_LOG);
        Ok(())
    }

    pub(super) fn background_paused(&self, component: &str) -> bool {
        let Some(gate) = &self.automation.gate else {
            return false;
        };
        match gate.check(component) {
            GateVerdict::Run => false,
            GateVerdict::Paused { first_report } => {
                if first_report {
                    self.ui.log(&ui_text::render(
                        ui_text::ESTOP_PAUSED_LOG,
                        &[("component", component)],
                    ));
                }
                true
            }
        }
    }
}
