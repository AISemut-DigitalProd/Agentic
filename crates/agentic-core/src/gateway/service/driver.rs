use crate::agent::PendingApproval;
use crate::approval::ConsentRequest;

const MAX_PREVIEW_CHARS: usize = 1500;
const CLIPPED_MARKER: &str = "…";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateRequest {
    pub consent: ConsentRequest,
    pub detail: String,
}

impl GateRequest {
    pub fn from_pending(pending: &PendingApproval) -> Self {
        let arguments = pending.arguments_preview();
        let detail = if arguments.is_null() {
            pending.detail()
        } else {
            let preview = serde_json::to_string_pretty(&arguments).unwrap_or_default();
            format!("{}\n{}", pending.detail(), clipped(&preview))
        };
        Self {
            consent: pending.request.clone(),
            detail,
        }
    }
}

fn clipped(text: &str) -> String {
    if text.chars().count() <= MAX_PREVIEW_CHARS {
        return text.to_string();
    }
    let head: String = text.chars().take(MAX_PREVIEW_CHARS).collect();
    format!("{head}{CLIPPED_MARKER}")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunStatus {
    Idle,
    Working,
    Approval(GateRequest),
    Question(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Submission {
    Accepted,
    Rejected,
}

pub trait AgentDriver: Send + Sync {
    fn submit(&self, text: &str) -> Submission;
    fn status(&self) -> RunStatus;
    fn take_answer(&self) -> Option<String>;
    fn allow(&self);
    fn deny(&self);
}
