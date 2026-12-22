use std::future::Future;
use std::pin::Pin;

use super::types::{Subsystem, WriteOrigin};

pub const DENIED_MESSAGE: &str = "Memory write denied by user. The change was not saved.";
const TRUTHY_FLAGS: [&str; 6] = ["on", "true", "yes", "1", "approve", "enabled"];

pub type ApprovalFuture<'a> = Pin<Box<dyn Future<Output = Option<bool>> + Send + 'a>>;

pub trait InlineApprovalPort: Send + Sync {
    fn confirm(&self, summary: &str) -> ApprovalFuture<'_>;
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WriteGateConfig {
    pub memory: bool,
    pub skills: bool,
}

impl WriteGateConfig {
    pub fn enabled(&self, subsystem: Subsystem) -> bool {
        match subsystem {
            Subsystem::Memory => self.memory,
            Subsystem::Skills => self.skills,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateDecision {
    pub allow: bool,
    pub blocked: bool,
    pub stage: bool,
    pub message: Option<String>,
}

impl GateDecision {
    fn allowed() -> Self {
        Self {
            allow: true,
            blocked: false,
            stage: false,
            message: None,
        }
    }

    fn denied() -> Self {
        Self {
            allow: false,
            blocked: true,
            stage: false,
            message: Some(DENIED_MESSAGE.to_string()),
        }
    }

    fn staged(subsystem: Subsystem) -> Self {
        Self {
            allow: false,
            blocked: false,
            stage: true,
            message: Some(staged_message(subsystem)),
        }
    }
}

pub fn parse_gate_flag(value: &str) -> bool {
    let normalized = value.trim().to_lowercase();
    TRUTHY_FLAGS.contains(&normalized.as_str())
}

pub fn staged_message(subsystem: Subsystem) -> String {
    let name = subsystem.as_str();
    format!(
        "Staged for approval ({name}.write_approval is on). Not yet saved - review with /{name} pending"
    )
}

pub async fn evaluate_gate(
    config: &WriteGateConfig,
    subsystem: Subsystem,
    origin: WriteOrigin,
    summary: &str,
    port: &dyn InlineApprovalPort,
) -> GateDecision {
    if !config.enabled(subsystem) {
        return GateDecision::allowed();
    }
    if subsystem == Subsystem::Skills || origin.is_background() {
        return GateDecision::staged(subsystem);
    }
    match port.confirm(summary).await {
        Some(true) => GateDecision::allowed(),
        Some(false) => GateDecision::denied(),
        None => GateDecision::staged(subsystem),
    }
}
