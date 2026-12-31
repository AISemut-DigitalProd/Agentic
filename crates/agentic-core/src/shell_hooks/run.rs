use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use tokio::io::AsyncWriteExt;
use tokio::process::Command;

use super::command::split_command_line;
use super::outcome::{BLOCK_EXIT_CODE, DEFAULT_BLOCK_MESSAGE, HookOutcome};
use super::response::{is_json_object, parse_response};
use super::spec::HookSpec;
use crate::sandbox::{LaunchEnv, launch_argv};

const STDERR_MESSAGE_LIMIT: usize = 400;

pub enum SpawnResult {
    Finished {
        code: Option<i32>,
        stdout: String,
        stderr: String,
    },
    TimedOut,
    Failed(String),
}

pub async fn spawn(spec: &HookSpec, stdin_json: &str, cwd: &Path) -> SpawnResult {
    let Some(argv) = split_command_line(&spec.command).filter(|argv| !argv.is_empty()) else {
        return SpawnResult::Failed(format!("command {:?} cannot be parsed", spec.command));
    };
    let argv = match launch_argv(argv, spec.origin, spec.sandbox, cwd, &LaunchEnv::detect()) {
        Ok(argv) => argv,
        Err(error) => return SpawnResult::Failed(format!("hook {}: {error}", spec.command)),
    };
    let mut child = match Command::new(&argv[0])
        .args(&argv[1..])
        .current_dir(cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
    {
        Ok(child) => child,
        Err(error) => return SpawnResult::Failed(error.to_string()),
    };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(stdin_json.as_bytes()).await;
    }
    let limit = Duration::from_secs(spec.timeout_seconds);
    match tokio::time::timeout(limit, child.wait_with_output()).await {
        Err(_) => SpawnResult::TimedOut,
        Ok(Err(error)) => SpawnResult::Failed(error.to_string()),
        Ok(Ok(output)) => SpawnResult::Finished {
            code: output.status.code(),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        },
    }
}

fn fail_closed_block(spec: &HookSpec, reason: &str) -> HookOutcome {
    HookOutcome::Block(format!("hook {} failed closed: {reason}", spec.command))
}

pub fn evaluate(spec: &HookSpec, result: SpawnResult) -> HookOutcome {
    let closed = spec.fail_closed && spec.event.is_blocking();
    let (code, stdout, stderr) = match result {
        SpawnResult::Failed(reason) => {
            return if closed {
                fail_closed_block(spec, &reason)
            } else {
                HookOutcome::Proceed
            };
        }
        SpawnResult::TimedOut => {
            let reason = format!("timed out after {}s", spec.timeout_seconds);
            return if closed {
                fail_closed_block(spec, &reason)
            } else {
                HookOutcome::Proceed
            };
        }
        SpawnResult::Finished {
            code,
            stdout,
            stderr,
        } => (code, stdout, stderr),
    };
    let parsed = parse_response(spec.event, &stdout);
    if code == Some(BLOCK_EXIT_CODE) && spec.event.is_blocking() {
        if let Some(block @ HookOutcome::Block(_)) = parsed {
            return block;
        }
        let message: String = stderr.trim().chars().take(STDERR_MESSAGE_LIMIT).collect();
        let message = if message.is_empty() {
            DEFAULT_BLOCK_MESSAGE.to_string()
        } else {
            message
        };
        return HookOutcome::Block(message);
    }
    let trimmed = stdout.trim();
    if parsed.is_none() && closed && !trimmed.is_empty() && !is_json_object(trimmed) {
        return fail_closed_block(spec, "unparseable stdout (expected a JSON object)");
    }
    parsed.unwrap_or(HookOutcome::Proceed)
}
