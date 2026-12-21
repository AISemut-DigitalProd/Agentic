use agentic_core::pet::{InterruptContext, should_interrupt};

use super::host::PetRuntime;

pub fn allows_interrupt(runtime: &PetRuntime, now_secs: u64, tab_hidden: bool) -> bool {
    should_interrupt(&InterruptContext {
        hidden: tab_hidden || !runtime.visible,
        sleeping: runtime.state.sleeping,
        focus_until: runtime.state.focus_until,
        now_secs,
        agent_coding: runtime.agent_coding,
    })
}
