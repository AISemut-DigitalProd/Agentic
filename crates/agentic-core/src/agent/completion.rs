use std::time::Duration;

use serde_json::Value;

use super::mcp_runner::McpOutcome;
use super::observation_event::Observation;
use super::question::Question;

#[derive(Debug, Clone, PartialEq)]
pub enum CompletionEvent {
    Observation(Observation),
    LiveContext(Option<Value>),
    Mcp(McpOutcome),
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
    Handled,
    Done {
        summary: String,
    },
    AskUser {
        question: Question,
    },
    Pause {
        observation: String,
        status: String,
    },
    Stop {
        reason: String,
    },
}
