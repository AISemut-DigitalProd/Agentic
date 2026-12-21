use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use super::capture::{cap_output, run_captured};
use super::opencli_args::parse_and_validate_args;
use crate::agent::{Failure, Observation, ToolTrace};
use crate::safety::fence_untrusted_content;

pub const OPENCLI_INSTALL_HINT: &str = "opencli is not installed on this machine. Install it with: npm install -g @jackwener/opencli (then run 'opencli doctor').";
const BINARY: &str = "opencli";
pub(crate) const MIN_TIMEOUT_SECS: u64 = 3;
pub(crate) const MAX_TIMEOUT_SECS: u64 = 30;
const POLL: Duration = Duration::from_millis(20);
const NOT_INSTALLED: &str = "not installed";
const NO_OUTPUT: &str = "opencli finished with no output.";

pub fn find_opencli_binary(dirs: &[PathBuf]) -> Option<PathBuf> {
    dirs.iter()
        .map(|dir| dir.join(BINARY))
        .find(|candidate| candidate.is_file())
}

pub fn run_opencli_with_bin(
    bin: &Path,
    args: &[String],
    timeout_secs: u64,
) -> Result<String, String> {
    let validated = parse_and_validate_args(args)?;
    if !bin.is_file() {
        return Err(OPENCLI_INSTALL_HINT.into());
    }
    let timeout = Duration::from_secs(timeout_secs.clamp(MIN_TIMEOUT_SECS, MAX_TIMEOUT_SECS));
    let mut command = Command::new(bin);
    command.args(&validated);
    let run = run_captured(command, timeout, POLL)
        .map_err(|error| format!("Failed to launch {}: {error}", bin.display()))?;
    if run.timed_out {
        return Err(format!(
            "opencli timed out after {}s. Try a narrower command.",
            timeout.as_secs()
        ));
    }
    let text = run.merged();
    if run.code != Some(0) {
        let status = format!("opencli exited with status {}.", run.status_label());
        let report = if text.is_empty() {
            status
        } else {
            format!("{status}\n{text}")
        };
        return Err(cap_output(report));
    }
    if text.is_empty() {
        return Ok(NO_OUTPUT.into());
    }
    Ok(cap_output(text))
}

pub fn opencli_observation(
    joined: &str,
    result: Result<String, String>,
    now: Instant,
) -> Observation {
    match result {
        Ok(text) => Observation::new(
            format!(
                "opencli '{joined}':\n{}",
                fence_untrusted_content(BINARY, &text)
            ),
            now,
        )
        .traced(ToolTrace::Succeeded(BINARY.into())),
        Err(error) if error.contains(NOT_INSTALLED) => {
            let report = format!(
                "opencli unavailable: {error} Do not retry blindly; fall back to web_search/web_extract or ask the user to install it."
            );
            Observation::new(report.clone(), now).traced(ToolTrace::Failed(BINARY.into(), report))
        }
        Err(error) => {
            let report = format!("opencli '{joined}' error: {error}");
            let failure = Failure {
                key: BINARY.into(),
                detail: report.clone(),
            };
            Observation::new(report, now).failed(Some(failure))
        }
    }
}
