use std::process::Command;

use agentic_core::settings::AppPaths;

use super::bwrap::{BWRAP, bwrap_args};
use super::docker::{DOCKER, docker_args};
use super::guard::{APP_DIR_EXPOSED, exposes_app_dirs};
use super::limits::{limited_command, limiter};
use super::mode::SandboxMode;
use super::process::run_with_timeout;
use super::seatbelt::seatbelt_command;
use super::spec::{SandboxOutput, SandboxSpec};

const DOCKER_GRACE_SECS: u64 = 5;
const TIMEOUT_EXIT_CODES: [i32; 2] = [124, 137];
const CONTAINER_PREFIX: &str = "agentic-sandbox-";

pub fn run_sandboxed(mode: SandboxMode, spec: &SandboxSpec) -> SandboxOutput {
    if spec.argv.is_empty() {
        return SandboxOutput::failure("Nothing to run.");
    }
    if !spec.work_dir.is_dir() {
        return SandboxOutput::failure("Invalid workspace directory.");
    }
    if exposes_app_dirs(spec, &AppPaths::from_env()) {
        return SandboxOutput::failure(APP_DIR_EXPOSED);
    }
    let result = match mode {
        SandboxMode::Seatbelt => run_seatbelt(spec),
        SandboxMode::Bwrap => run_bwrap(spec),
        SandboxMode::Docker => run_docker(spec),
    };
    let mut output = result.unwrap_or_else(SandboxOutput::failure);
    if output.timed_out {
        output.stderr = format!(
            "Execution timed out after {} seconds.\n{}",
            spec.timeout.as_secs(),
            output.stderr
        );
    }
    output
}

fn run_seatbelt(spec: &SandboxSpec) -> Result<SandboxOutput, String> {
    let command = seatbelt_command(spec);
    run_with_timeout(command, spec.stdin.clone(), spec.timeout, &spec.cancel)
        .map_err(|error| format!("Failed to start Seatbelt sandbox: {error}"))
}

fn run_bwrap(spec: &SandboxSpec) -> Result<SandboxOutput, String> {
    let command = limited_command(limiter(), BWRAP, &bwrap_args(spec));
    run_with_timeout(command, spec.stdin.clone(), spec.timeout, &spec.cancel)
        .map_err(|error| format!("Failed to start bwrap sandbox: {error}"))
}

fn run_docker(spec: &SandboxSpec) -> Result<SandboxOutput, String> {
    let name = container_name()?;
    let mut command = Command::new(DOCKER);
    command.args(docker_args(spec, &name, current_user().as_deref()));
    let limit = spec.timeout + std::time::Duration::from_secs(DOCKER_GRACE_SECS);
    let mut output =
        run_with_timeout(command, spec.stdin.clone(), limit, &spec.cancel).map_err(|error| {
            format!(
                "Docker sandbox unavailable: {error}. Install and start Docker, or pick Auto/Bwrap."
            )
        })?;
    if output.timed_out || spec.cancel.is_cancelled() {
        let _ = Command::new(DOCKER).args(["kill", &name]).output();
    }
    output.timed_out =
        output.timed_out || TIMEOUT_EXIT_CODES.contains(&output.exit_code.unwrap_or_default());
    Ok(output)
}

fn container_name() -> Result<String, String> {
    let nonce = getrandom::u64().map_err(|error| error.to_string())?;
    Ok(format!("{CONTAINER_PREFIX}{nonce:016x}"))
}

fn current_user() -> Option<String> {
    let id = |flag: &str| {
        Command::new("id")
            .arg(flag)
            .output()
            .ok()
            .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
            .filter(|value| !value.is_empty())
    };
    Some(format!("{}:{}", id("-u")?, id("-g")?))
}
