use agentic_core::llm::NO_MODELS_ERROR;
use serde_json::json;

use crate::drive::{MODEL_UNAVAILABLE, NEEDS_INPUT, RUN_CANCELLED, RUN_PAUSED};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunStatus {
    Success,
    Failed,
    NeedsInput,
    ModelUnavailable,
    Paused,
    Cancelled,
}

impl RunStatus {
    pub fn exit_code(self) -> u8 {
        match self {
            RunStatus::Success => 0,
            RunStatus::Failed => 1,
            RunStatus::NeedsInput => 2,
            RunStatus::ModelUnavailable => 3,
            RunStatus::Paused => 4,
            RunStatus::Cancelled => 130,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            RunStatus::Success => "success",
            RunStatus::Failed => "failed",
            RunStatus::NeedsInput => "needs_input",
            RunStatus::ModelUnavailable => "model_unavailable",
            RunStatus::Paused => "paused",
            RunStatus::Cancelled => "cancelled",
        }
    }

    pub fn from_error(message: &str) -> Self {
        if message.starts_with(NEEDS_INPUT) {
            RunStatus::NeedsInput
        } else if message.starts_with(MODEL_UNAVAILABLE) || message == NO_MODELS_ERROR {
            RunStatus::ModelUnavailable
        } else if message.starts_with(RUN_PAUSED) {
            RunStatus::Paused
        } else if message == RUN_CANCELLED {
            RunStatus::Cancelled
        } else {
            RunStatus::Failed
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct RunReport {
    pub stdout: Option<String>,
    pub stderr: Option<String>,
    pub exit_code: u8,
}

fn split_result(result: Result<String, String>) -> (RunStatus, String) {
    match result {
        Ok(answer) => (RunStatus::Success, answer),
        Err(message) => (RunStatus::from_error(&message), message),
    }
}

pub fn build_stream_final(result: Result<String, String>) -> RunReport {
    let (status, text) = split_result(result);
    let exit_code = status.exit_code();
    let body = json!({
        "type": "final",
        "status": status.name(),
        "answer": text,
        "exit_code": exit_code,
    });
    RunReport {
        stdout: Some(body.to_string()),
        stderr: None,
        exit_code,
    }
}

pub fn build_report(result: Result<String, String>, json_output: bool) -> RunReport {
    let (status, text) = split_result(result);
    let exit_code = status.exit_code();
    if json_output {
        let body = json!({
            "status": status.name(),
            "answer": text,
            "exit_code": exit_code,
        });
        return RunReport {
            stdout: Some(body.to_string()),
            stderr: None,
            exit_code,
        };
    }
    match status {
        RunStatus::Success => RunReport {
            stdout: Some(text),
            stderr: None,
            exit_code,
        },
        _ => RunReport {
            stdout: None,
            stderr: Some(text),
            exit_code,
        },
    }
}
