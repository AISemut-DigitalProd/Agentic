use std::path::PathBuf;
use std::time::Duration;

use agentic_core::code::CancelFlag;

pub const WORK_MOUNT: &str = "/workspace";
pub const MEMORY_LIMIT_MB: u64 = 512;
pub const CPU_LIMIT: u32 = 1;
pub const MIN_TIMEOUT_SECS: u64 = 1;
pub const MAX_TIMEOUT_SECS: u64 = 120;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mount {
    pub host: PathBuf,
    pub guest: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SandboxSpec {
    pub argv: Vec<String>,
    pub work_dir: PathBuf,
    pub read_only: Vec<Mount>,
    pub env: Vec<(String, String)>,
    pub stdin: Option<String>,
    pub docker_image: String,
    pub timeout: Duration,
    pub cancel: CancelFlag,
}

impl SandboxSpec {
    pub fn new(argv: Vec<String>, work_dir: PathBuf, timeout_secs: u64) -> Self {
        Self {
            argv,
            work_dir,
            read_only: Vec::new(),
            env: Vec::new(),
            stdin: None,
            docker_image: String::new(),
            timeout: clamp_timeout(timeout_secs),
            cancel: CancelFlag::default(),
        }
    }

    pub fn with_mount(mut self, host: PathBuf, guest: &str) -> Self {
        self.read_only.push(Mount {
            host,
            guest: guest.to_string(),
        });
        self
    }

    pub fn with_env(mut self, key: &str, value: &str) -> Self {
        self.env.push((key.to_string(), value.to_string()));
        self
    }

    pub fn with_stdin(mut self, input: &str) -> Self {
        self.stdin = Some(input.to_string());
        self
    }

    pub fn with_cancel(mut self, cancel: &CancelFlag) -> Self {
        self.cancel = cancel.clone();
        self
    }

    pub fn with_docker_image(mut self, image: &str) -> Self {
        self.docker_image = image.to_string();
        self
    }
}

pub fn clamp_timeout(timeout_secs: u64) -> Duration {
    Duration::from_secs(timeout_secs.clamp(MIN_TIMEOUT_SECS, MAX_TIMEOUT_SECS))
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SandboxOutput {
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub timed_out: bool,
}

impl SandboxOutput {
    pub fn failure(message: impl Into<String>) -> Self {
        Self {
            stderr: message.into(),
            ..Self::default()
        }
    }

    pub fn success(&self) -> bool {
        !self.timed_out && self.exit_code == Some(0)
    }
}
