use std::env;
use std::ffi::OsString;
use std::process::{Command, Stdio};
use std::time::Duration;

use super::args::{build_args, split_simple_args};
use super::detect::{detect_binary, extra_search_dirs};
use super::idle::{IdleHooks, collect_child_with_idle_timeout};
use super::meta::meta;
use super::registry::cli_config;
use crate::llm::{Chunk, ErrorKind, LlmError};
use crate::safety::app_env_names;

const EMPTY_PROMPT_ERROR: &str = "Empty prompt for CLI agent";

fn path_with_extra_dirs() -> Option<OsString> {
    let mut dirs: Vec<_> = env::var_os("PATH")
        .map(|path| env::split_paths(&path).collect())
        .unwrap_or_default();
    dirs.extend(extra_search_dirs());
    env::join_paths(dirs).ok()
}

pub fn execute_cli(
    id: &str,
    prompt: &str,
    idle_timeout: Duration,
    hooks: &mut IdleHooks<'_>,
) -> Result<String, LlmError> {
    let Some(agent) = meta(id) else {
        let message = format!("Unknown CLI agent: {id}");
        return Err(LlmError::new(message, ErrorKind::PermanentModel));
    };
    let config = cli_config(agent.id);
    let Some(binary) = detect_binary(agent.id, &config.command) else {
        let message = match (config.command.trim().is_empty(), agent.default_bin) {
            (true, Some(bin)) => format!(
                "{} not found. Install `{bin}` or set its path in CLI Agents.",
                agent.label
            ),
            (true, None) => format!(
                "Set a compatible command for {} in CLI Agents.",
                agent.label
            ),
            (false, _) => format!(
                "Command for {} not found. Check its path in CLI Agents.",
                agent.label
            ),
        };
        return Err(LlmError::new(message, ErrorKind::PermanentModel));
    };
    if prompt.trim().is_empty() {
        return Err(LlmError::new(EMPTY_PROMPT_ERROR, ErrorKind::BadRequest));
    }
    if agent.id == "lmstudio"
        && !split_simple_args(&config.extra_args)
            .first()
            .is_some_and(|model| !model.starts_with('-'))
    {
        return Err(LlmError::new(
            "Enter a model ID from `lms ls` as the first Extra arguments value for LM Studio.",
            ErrorKind::BadRequest,
        ));
    }
    let mut command = Command::new(binary);
    command
        .args(build_args(agent.id, prompt, &config.extra_args))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for name in app_env_names() {
        command.env_remove(name);
    }
    if let Some(path) = path_with_extra_dirs() {
        command.env("PATH", path);
    }
    let mut child = command.spawn().map_err(|error| {
        let message = format!("Failed to start {}: {error}", agent.label);
        LlmError::new(message, ErrorKind::Transient)
    })?;
    let output = collect_child_with_idle_timeout(&mut child, agent.label, idle_timeout, hooks)?;
    let stdout = output.stdout.trim().to_string();
    if !output.status.success() && stdout.is_empty() {
        let message = match output.stderr.is_empty() {
            true => format!("{} exited with status {}", agent.label, output.status),
            false => format!("{}: {}", agent.label, output.stderr),
        };
        return Err(LlmError::new(message, ErrorKind::Transient));
    }
    if stdout.is_empty() && !output.stderr.is_empty() {
        (hooks.on_chunk)(Chunk::Content(output.stderr.clone()));
        return Ok(output.stderr);
    }
    Ok(stdout)
}
