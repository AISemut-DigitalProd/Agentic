use std::env;
use std::process::{Command, Stdio};

use super::bwrap::BWRAP;
use super::docker::DOCKER;

pub const SANDBOX_MODE_ENV: &str = "AGENTIC_SANDBOX_MODE";
pub const MODE_HELP: &str = "Code sandbox unavailable. Install bubblewrap (sudo apt install bubblewrap) for the default sandbox, or install and start Docker, then pick Auto, Bwrap, or Docker in Settings. If bubblewrap is installed but still fails, your system may block unprivileged user namespaces (on Ubuntu 24.04, an AppArmor profile for bwrap or the kernel.apparmor_restrict_unprivileged_userns setting). Code is never run unsandboxed.";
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
    Bwrap,
    Docker,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Availability {
    pub bwrap: bool,
    pub docker: bool,
}

impl Availability {
    pub fn probe() -> Self {
        Self {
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
        &from_env
    };
    raw.trim().to_ascii_lowercase()
}

pub fn resolve_mode(requested: &str, available: Availability) -> Result<SandboxMode, String> {
    match requested {
        "bwrap" | "local" => Ok(SandboxMode::Bwrap),
        "docker" => Ok(SandboxMode::Docker),
        "auto" | "" if available.bwrap => Ok(SandboxMode::Bwrap),
        "auto" | "" if available.docker => Ok(SandboxMode::Docker),
        "auto" | "" => Err(MODE_HELP.into()),
        other => Err(format!(
            "Unrecognized sandbox mode '{other}'. Pick Auto, Bwrap, or Docker in Settings."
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
