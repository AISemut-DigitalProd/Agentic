use std::io::{Read, Write};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use agentic_core::code::CancelFlag;

use super::spec::SandboxOutput;

pub const MAX_CAPTURE: usize = 24_000;
const POLL_INTERVAL: Duration = Duration::from_millis(20);
const READ_CHUNK: usize = 4096;

pub fn run_with_timeout(
    mut command: Command,
    stdin: Option<String>,
    timeout: Duration,
    cancel: &CancelFlag,
) -> Result<SandboxOutput, String> {
    let mut child = command
        .stdin(if stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0)
        .spawn()
        .map_err(|error| error.to_string())?;
    let writer = feed_stdin(&mut child, stdin);
    let stdout = child.stdout.take().map(spawn_reader);
    let stderr = child.stderr.take().map(spawn_reader);
    let (exit_code, timed_out) = wait_or_kill(&mut child, timeout, cancel);
    if let Some(writer) = writer {
        let _ = writer.join();
    }
    Ok(SandboxOutput {
        exit_code,
        stdout: collect(stdout),
        stderr: collect(stderr),
        timed_out,
    })
}

fn feed_stdin(child: &mut Child, stdin: Option<String>) -> Option<JoinHandle<()>> {
    let input = stdin?;
    let mut pipe = child.stdin.take()?;
    Some(thread::spawn(move || {
        let _ = pipe.write_all(input.as_bytes());
    }))
}

fn wait_or_kill(child: &mut Child, timeout: Duration, cancel: &CancelFlag) -> (Option<i32>, bool) {
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return (status.code(), false),
            Ok(None) if cancel.is_cancelled() => {
                kill_group(child);
                return (None, false);
            }
            Ok(None) if start.elapsed() < timeout => thread::sleep(POLL_INTERVAL),
            result => {
                kill_group(child);
                return (None, result.is_ok());
            }
        }
    }
}

pub(crate) fn kill_group(child: &mut Child) {
    let _ = Command::new("kill")
        .args(["-KILL", "--", &format!("-{}", child.id())])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    let _ = child.kill();
    let _ = child.wait();
}

pub(crate) fn spawn_reader(pipe: impl Read + Send + 'static) -> JoinHandle<String> {
    thread::spawn(move || read_tail(pipe))
}

fn read_tail(mut pipe: impl Read) -> String {
    let mut captured = Vec::with_capacity(MAX_CAPTURE);
    let mut chunk = [0; READ_CHUNK];
    while let Ok(count) = pipe.read(&mut chunk) {
        if count == 0 {
            break;
        }
        captured.extend_from_slice(&chunk[..count]);
        if captured.len() > MAX_CAPTURE {
            captured.drain(..captured.len() - MAX_CAPTURE);
        }
    }
    String::from_utf8_lossy(&captured).into_owned()
}

fn collect(reader: Option<JoinHandle<String>>) -> String {
    reader
        .and_then(|reader| reader.join().ok())
        .unwrap_or_default()
}
