use std::env;
use std::process::{Command, Stdio};

use super::bwrap::BWRAP;
use super::docker::DOCKER;
use super::seatbelt::seatbelt_available;

pub const SANDBOX_MODE_ENV: &str = "AGENTIC_SANDBOX_MODE";
#[cfg(target_os = "macos")]
pub const MODE_HELP: &str = "Code sandbox unavailable. Ensure macOS Seatbelt (/usr/bin/sandbox-exec) or Docker Desktop is available, then pick Auto, Seatbelt, or Docker in Settings. Code is never run unsandboxed.";
#[cfg(not(target_os = "macos"))]
pub const MODE_HELP: &str = "Code sandbox unavailable. Install bubblewrap (sudo apt install bubblewrap) for the default sandbox, or install and start Docker, then pick Auto, Bwrap, or Docker in Settings. Code is never run unsandboxed.";
const BWRAP_PROBE_ARGS: [&str; 7] = [
    "--ro-bind",
    "/",
    "/",
    "--unshare-all",
    "--die-with-parent",
    "--",
    "true",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SandboxMode {
    Seatbelt,
    Bwrap,
    Docker,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Availability {
    pub seatbelt: bool,
    pub bwrap: bool,
    pub docker: bool,
}

impl Availability {
    pub fn probe() -> Self {
        Self {
            seatbelt: seatbelt_available(),
            bwrap: succeeds(BWRAP, &BWRAP_PROBE_ARGS),
            docker: succeeds(DOCKER, &["info", "--format", "{{.ServerVersion}}"]),
        }
    }
}

pub fn configured_mode(requested: &str) -> String {
    let from_env = env::var(SANDBOX_MODE_ENV).unwrap_or_default();
    let raw = if from_env.trim().is_empty() {
        requested
    } else {
        &env::var(SANDBOX_MODE_ENV).unwrap_or_default()
    };
    raw.trim().to_ascii_lowercase()
}

pub fn resolve_mode(requested: &str, available: Availability) -> Result<SandboxMode, String> {
    match requested {
        "seatbelt" => Ok(SandboxMode::Seatbelt),
        "bwrap" => Ok(SandboxMode::Bwrap),
        "local" if available.seatbelt => Ok(SandboxMode::Seatbelt),
        "local" => Ok(SandboxMode::Bwrap),
        "docker" => Ok(SandboxMode::Docker),
        "auto" | "" if available.seatbelt => Ok(SandboxMode::Seatbelt),
        "auto" | "" if available.bwrap => Ok(SandboxMode::Bwrap),
        "auto" | "" if available.docker => Ok(SandboxMode::Docker),
        "auto" | "" => Err(MODE_HELP.into()),
        other => Err(format!(
            "Unrecognized sandbox mode '{other}'. Pick Auto, Seatbelt, Bwrap, or Docker in Settings."
        )),
    }
}

fn succeeds(program: &str, args: &[&str]) -> bool {
    Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}
