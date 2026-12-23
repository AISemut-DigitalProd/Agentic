use crate::approval::ConsentRequest;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunStatus {
    Idle,
    Working,
    Approval(ConsentRequest),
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
