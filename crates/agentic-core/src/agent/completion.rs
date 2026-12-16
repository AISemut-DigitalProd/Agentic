use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompletionEvent {
    Observation { text: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionOutcome {
    Continue {
        observation: String,
    },
    Wait {
        observation: String,
        delay: Duration,
    },
    Async,
    Done {
        summary: String,
    },
    AskUser {
        question: String,
    },
    Stop {
        reason: String,
    },
}
