use std::path::PathBuf;

use serde_json::Value;

use super::cancel::CancelFlag;

pub const MAX_SOURCE_BYTES: usize = 64 * 1024;
pub const PYTHON_DEFAULT_TIMEOUT: u64 = 30;
pub const RUN_CODE_DEFAULT_TIMEOUT: u64 = 10;
pub const RUN_CODE_MAX_TIMEOUT: u64 = 20;
pub const RUST_DEFAULT_TIMEOUT: u64 = 15;
pub const RUST_MIN_TIMEOUT: u64 = 1;
pub const RUST_MAX_TIMEOUT: u64 = 30;
pub const SCRIPT_DEFAULT_TIMEOUT: u64 = 30;
pub const SCRIPT_MAX_TIMEOUT: u64 = 120;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeTool {
    RunCode,
    ExecutePython,
    ExecuteRust,
    RunScript,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CodeJob {
    Python {
        work_dir: PathBuf,
        shared_dir: PathBuf,
        code: String,
        timeout_secs: u64,
    },
    Rust {
        code: String,
        input: String,
        timeout_secs: u64,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct CodeOutcome {
    pub tool: CodeTool,
    pub result: Value,
}

pub trait CodeSandbox: Send + Sync {
    fn run(&self, job: &CodeJob, cancel: &CancelFlag) -> Value;
}
