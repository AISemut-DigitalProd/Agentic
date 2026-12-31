use std::sync::mpsc::Sender;

use agentic_core::agent::CompletionEvent;

use super::HostRuntime;

pub(super) struct PreparedRuntime {
    pub(super) runtime: HostRuntime,
    pub(super) completions: Sender<CompletionEvent>,
}

pub(super) enum InstallOutcome {
    Installed,
    Busy(Box<PreparedRuntime>),
    Superseded,
}
