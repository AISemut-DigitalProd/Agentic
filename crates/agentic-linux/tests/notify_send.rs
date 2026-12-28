use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::{Duration, Instant};

use agentic_linux::notify::{DesktopNotifier, NOTIFY_TIMED_OUT};
use tempfile::TempDir;

const SHORT_TIMEOUT: Duration = Duration::from_millis(300);
const LONG_TIMEOUT: Duration = Duration::from_secs(5);
const EXECUTABLE: u32 = 0o755;

fn script(dir: &Path, name: &str, body: &str) -> String {
    let path = dir.join(name);
    fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(EXECUTABLE)).unwrap();
    path.to_string_lossy().into_owned()
}

fn passes_title_and_body_as_plain_arguments() {
    let dir = TempDir::new().unwrap();
    let log = dir.path().join("args.txt");
    let program = script(
        dir.path(),
        "fake-notify",
        &format!("printf '%s\\n' \"$@\" > {}", log.display()),
    );
    let notifier = DesktopNotifier::with_program(&program, LONG_TIMEOUT);
    notifier.send("-Judul; rm", "isi $(x)").unwrap();
    let recorded = fs::read_to_string(log).unwrap();
    let lines: Vec<&str> = recorded.lines().collect();
    assert_eq!(&lines[2..], ["--", "-Judul; rm", "isi $(x)"]);
}

fn a_slow_program_is_killed_at_the_timeout() {
    let dir = TempDir::new().unwrap();
    let program = script(dir.path(), "slow-notify", "sleep 30");
    let notifier = DesktopNotifier::with_program(&program, SHORT_TIMEOUT);
    let started = Instant::now();
    let outcome = notifier.send("a", "b");
    assert_eq!(outcome, Err(NOTIFY_TIMED_OUT.to_string()));
    assert!(started.elapsed() < LONG_TIMEOUT);
}

fn a_missing_program_and_a_failing_program_are_errors() {
    let dir = TempDir::new().unwrap();
    let missing = DesktopNotifier::with_program("no-such-notify-binary", LONG_TIMEOUT);
    assert!(missing.send("a", "b").is_err());
    let failing = script(dir.path(), "fail-notify", "exit 3");
    assert!(
        DesktopNotifier::with_program(&failing, LONG_TIMEOUT)
            .send("a", "b")
            .is_err()
    );
}

#[test]
fn notifier_behaviour_runs_sequentially_to_avoid_exec_races() {
    passes_title_and_body_as_plain_arguments();
    a_slow_program_is_killed_at_the_timeout();
    a_missing_program_and_a_failing_program_are_errors();
}
