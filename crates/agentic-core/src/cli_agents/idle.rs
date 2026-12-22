use std::io::{BufRead, BufReader, Read};
use std::process::{Child, ExitStatus};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::llm::{Chunk, ErrorKind, LlmError};

pub const CLI_IDLE_TIMEOUT: Duration = Duration::from_secs(90);
const WAIT_TICK: Duration = Duration::from_secs(1);
const EXIT_POLL: Duration = Duration::from_millis(50);
const LINE_SEPARATOR: &str = "\n";

#[derive(Debug)]
pub struct ChildOutput {
    pub stdout: String,
    pub stderr: String,
    pub status: ExitStatus,
}

pub struct IdleHooks<'a> {
    pub on_chunk: &'a mut dyn FnMut(Chunk),
    pub on_wait: &'a mut dyn FnMut(Duration),
}

fn transient(message: String) -> LlmError {
    LlmError::new(message, ErrorKind::Transient)
}

fn spawn_stderr_reader(child: &mut Child) -> JoinHandle<String> {
    let stderr = child.stderr.take();
    thread::spawn(move || {
        let mut text = String::new();
        if let Some(mut stream) = stderr {
            let _ = stream.read_to_string(&mut text);
        }
        text
    })
}

fn spawn_stdout_reader(child: &mut Child) -> mpsc::Receiver<String> {
    let (sender, receiver) = mpsc::channel();
    let stdout = child.stdout.take();
    thread::spawn(move || {
        let Some(stream) = stdout else { return };
        for line in BufReader::new(stream).lines().map_while(Result::ok) {
            if sender.send(line).is_err() {
                return;
            }
        }
    });
    receiver
}

fn kill_and_collect(child: &mut Child, stderr_reader: JoinHandle<String>) -> String {
    let _ = child.kill();
    let _ = child.wait();
    stderr_reader.join().unwrap_or_default().trim().to_string()
}

fn timeout_error(label: &str, idle_timeout: Duration, stderr: &str, reason: &str) -> LlmError {
    let seconds = idle_timeout.as_secs();
    let mut message = format!("{label} timed out after {seconds}s {reason}");
    if !stderr.is_empty() {
        message.push_str(&format!(" Stderr: {stderr}"));
    }
    transient(message)
}

pub fn collect_child_with_idle_timeout(
    child: &mut Child,
    label: &str,
    idle_timeout: Duration,
    hooks: &mut IdleHooks<'_>,
) -> Result<ChildOutput, LlmError> {
    let stderr_reader = spawn_stderr_reader(child);
    let lines = spawn_stdout_reader(child);
    let poll = idle_timeout.min(WAIT_TICK);
    let mut stdout = String::new();
    let mut last_output = Instant::now();
    loop {
        match lines.recv_timeout(poll) {
            Ok(line) => {
                last_output = Instant::now();
                let piece = if stdout.is_empty() {
                    line
                } else {
                    format!("{LINE_SEPARATOR}{line}")
                };
                stdout.push_str(&piece);
                (hooks.on_chunk)(Chunk::Content(piece));
            }
            Err(RecvTimeoutError::Timeout) => {
                let idle = last_output.elapsed();
                if idle >= idle_timeout {
                    let stderr = kill_and_collect(child, stderr_reader);
                    let reason =
                        "with no output. Check if it is waiting for login/input or try again.";
                    return Err(timeout_error(label, idle_timeout, &stderr, reason));
                }
                (hooks.on_wait)(idle);
            }
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    let status = wait_for_exit(child, label, idle_timeout)?;
    let stderr = stderr_reader.join().unwrap_or_default().trim().to_string();
    Ok(ChildOutput {
        stdout,
        stderr,
        status,
    })
}

fn wait_for_exit(
    child: &mut Child,
    label: &str,
    idle_timeout: Duration,
) -> Result<ExitStatus, LlmError> {
    let deadline = Instant::now() + idle_timeout;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status),
            Ok(None) if Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(timeout_error(
                    label,
                    idle_timeout,
                    "",
                    "waiting for process exit.",
                ));
            }
            Ok(None) => thread::sleep(EXIT_POLL),
            Err(error) => return Err(transient(format!("{label} wait error: {error}"))),
        }
    }
}
