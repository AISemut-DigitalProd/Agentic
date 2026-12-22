use std::process::{Command, Stdio};
use std::time::Duration;

use agentic_core::cli_agents::{IdleHooks, collect_child_with_idle_timeout};
use agentic_core::llm::{Chunk, ErrorKind};

const SHORT_TIMEOUT: Duration = Duration::from_millis(1500);
const LONG_TIMEOUT: Duration = Duration::from_secs(10);

fn spawn(script: &str) -> std::process::Child {
    Command::new("sh")
        .args(["-c", script])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap()
}

#[test]
fn silent_child_is_killed_after_idle_timeout() {
    let mut child = spawn("sleep 30");
    let mut waits = 0u32;
    let mut on_chunk = |_: Chunk| {};
    let mut on_wait = |_: Duration| waits += 1;
    let mut hooks = IdleHooks {
        on_chunk: &mut on_chunk,
        on_wait: &mut on_wait,
    };
    let error =
        collect_child_with_idle_timeout(&mut child, "fake", SHORT_TIMEOUT, &mut hooks).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Transient);
    assert!(error.message.contains("timed out"));
    assert!(waits >= 1);
    assert!(child.try_wait().unwrap().is_some());
}

#[test]
fn chatty_child_completes_and_streams_lines() {
    let mut child = spawn("echo one; echo two");
    let mut chunks = Vec::new();
    let mut on_chunk = |chunk: Chunk| chunks.push(chunk);
    let mut on_wait = |_: Duration| {};
    let mut hooks = IdleHooks {
        on_chunk: &mut on_chunk,
        on_wait: &mut on_wait,
    };
    let output =
        collect_child_with_idle_timeout(&mut child, "fake", LONG_TIMEOUT, &mut hooks).unwrap();
    assert_eq!(output.stdout, "one\ntwo");
    assert!(output.status.success());
    assert_eq!(chunks.len(), 2);
}
