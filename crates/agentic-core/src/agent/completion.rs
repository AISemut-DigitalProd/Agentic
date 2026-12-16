use std::time::Duration;

use super::observation_event::Observation;

#[derive(Debug, Clone, PartialEq)]
pub enum CompletionEvent {
    Observation(Observation),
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
