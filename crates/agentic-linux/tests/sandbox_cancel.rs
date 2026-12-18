use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use agentic_core::code::CancelFlag;
use agentic_linux::sandbox::run_with_timeout;

const LONG_SLEEP: &str = "30";
const TIMEOUT: Duration = Duration::from_secs(30);
const CANCEL_AFTER: Duration = Duration::from_millis(100);
const CANCEL_DEADLINE: Duration = Duration::from_secs(5);

#[test]
fn cancelling_kills_a_running_process() {
    let cancel = CancelFlag::default();
    let trigger = cancel.clone();
    thread::spawn(move || {
        thread::sleep(CANCEL_AFTER);
        trigger.cancel();
    });
    let mut command = Command::new("sleep");
    command.arg(LONG_SLEEP);
    let started = Instant::now();
    let output = run_with_timeout(command, None, TIMEOUT, &cancel).unwrap();
    assert!(started.elapsed() < CANCEL_DEADLINE);
    assert!(!output.timed_out);
    assert_eq!(output.exit_code, None);
}
