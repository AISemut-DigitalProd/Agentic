use std::time::Instant;

use serde_json::Value;

use super::builtin::builtin_name;
use super::builtin_memory::{ADD_OP, MEMORY_UNAVAILABLE, run_memory_op};
use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use super::write_summary::REMEMBER_TOOL;
use crate::ui_text::{self, WRITE_APPROVED_LOG, WRITE_DISCARDED_LOG, WRITE_MISSING_LOG};
use crate::write_approval::{PendingWrite, Subsystem};

const MEMORY_OP_KEY: &str = "op";
const REPLAY_UNSUPPORTED: &str = "This pending write can no longer be applied.";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn approve_pending_write(&mut self, subsystem: Subsystem, id: &str, now: Instant) -> bool {
        let Some(record) = self.take_pending(subsystem, id) else {
            self.ui.log(WRITE_MISSING_LOG);
            return false;
        };
        self.safeguards.background_writes = record.origin.is_background();
        let out = self.replay_write(subsystem, &record.payload, now);
        self.safeguards.background_writes = false;
        self.ui.log(&ui_text::render(
            WRITE_APPROVED_LOG,
            &[("subsystem", subsystem.as_str()), ("out", &out)],
        ));
        true
    }

    pub fn discard_pending_write(&mut self, subsystem: Subsystem, id: &str) -> bool {
        if self.take_pending(subsystem, id).is_none() {
            self.ui.log(WRITE_MISSING_LOG);
            return false;
        }
        self.ui.log(&ui_text::render(
            WRITE_DISCARDED_LOG,
            &[("subsystem", subsystem.as_str())],
        ));
        true
    }

    fn take_pending(&self, subsystem: Subsystem, id: &str) -> Option<PendingWrite> {
        let store = &self.safeguards.write_gate.as_ref()?.store;
        let record = store.get_pending(subsystem, id)?;
        store.discard_pending(subsystem, id).then_some(record)
    }

    fn replay_write(&mut self, subsystem: Subsystem, action: &Value, now: Instant) -> String {
        match subsystem {
            Subsystem::Memory => self.replay_memory(action),
            Subsystem::Skills => match self.try_builtin(action, now) {
                Some(ActionOutcome::Continue { observation }) => observation,
                _ => REPLAY_UNSUPPORTED.to_string(),
            },
        }
    }

    fn replay_memory(&self, action: &Value) -> String {
        let Some(memory) = self.memory.as_ref() else {
            return MEMORY_UNAVAILABLE.to_string();
        };
        let op = match builtin_name(action) {
            REMEMBER_TOOL => ADD_OP,
            _ => action[MEMORY_OP_KEY].as_str().unwrap_or(ADD_OP),
        };
        run_memory_op(memory, op, action)
    }
}
