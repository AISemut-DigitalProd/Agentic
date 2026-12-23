use std::time::Duration;

use serde_json::Value;

use super::mcp_runner::McpOutcome;
use super::observation_event::Observation;
use super::question::Question;
use super::script_approval::ScriptApproval;
use super::script_bridge::ScriptCall;
use crate::cli_agents::CliNotice;
use crate::code::CodeOutcome;
use crate::delegate::DelegateOutcome;
use crate::external::PaperBananaOutcome;
use crate::fibo::FiboOutcome;

#[derive(Debug, Clone, PartialEq)]
pub enum CompletionEvent {
    Observation(Observation),
    LiveContext(Option<Value>),
    Mcp(McpOutcome),
    Code(CodeOutcome),
    Delegate(DelegateOutcome),
    Fibo(FiboOutcome),
    PaperBanana(PaperBananaOutcome),
    ScriptCall(ScriptCall),
    ScriptApproval(ScriptApproval),
    CliNotice(CliNotice),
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
