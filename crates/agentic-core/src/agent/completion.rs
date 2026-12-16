use std::time::Duration;

use serde_json::Value;

use super::observation_event::Observation;

#[derive(Debug, Clone, PartialEq)]
pub enum CompletionEvent {
    Observation(Observation),
    LiveContext(Option<Value>),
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
