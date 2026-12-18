use std::sync::OnceLock;

use agentic_core::code::{CancelFlag, CodeJob, CodeSandbox, code_failure};
use serde_json::Value;

use super::python::execute_python;
use super::rust::execute_rust;
use crate::sandbox::{Availability, SandboxMode, configured_mode, resolve_mode};

pub struct LinuxCodeSandbox {
    requested_mode: String,
}

impl LinuxCodeSandbox {
    pub fn new(requested_mode: &str) -> Self {
        Self {
            requested_mode: requested_mode.to_string(),
        }
    }

    fn mode(&self) -> Result<SandboxMode, String> {
        static AVAILABLE: OnceLock<Availability> = OnceLock::new();
        let available = *AVAILABLE.get_or_init(Availability::probe);
        resolve_mode(&configured_mode(&self.requested_mode), available)
    }
}

impl CodeSandbox for LinuxCodeSandbox {
    fn run(&self, job: &CodeJob, cancel: &CancelFlag) -> Value {
        let mode = match self.mode() {
            Ok(mode) => mode,
            Err(error) => return code_failure(&error),
        };
        match job {
            CodeJob::Python {
                work_dir,
                shared_dir,
                code,
                timeout_secs,
            } => execute_python(mode, work_dir, shared_dir, code, *timeout_secs, cancel),
            CodeJob::Rust {
                code,
                input,
                timeout_secs,
            } => execute_rust(mode, code, input, *timeout_secs, cancel),
        }
    }
}
