use agentic_core::agent::SmartApproval;

use crate::resume_target::ResumeTarget;

#[derive(Clone, Default)]
pub struct RunOptions {
    pub yes: bool,
    pub plan: bool,
    pub stream: bool,
    pub resume: Option<ResumeTarget>,
    pub smart: Option<SmartApproval>,
}

impl RunOptions {
    pub fn new(yes: bool) -> Self {
        Self {
            yes,
            ..Self::default()
        }
    }
}
