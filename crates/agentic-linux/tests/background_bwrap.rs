use std::sync::Arc;
use std::thread::sleep;
use std::time::{Duration, Instant};

use agentic_core::background_process::{ProcessRegistry, ProcessReport, ProcessStatus};
use agentic_linux::sandbox::Availability;
use agentic_linux::script::LinuxProcessLauncher;
use tempfile::TempDir;

const WAIT_LIMIT: Duration = Duration::from_secs(10);
const WAIT_STEP: Duration = Duration::from_millis(50);

fn registry() -> ProcessRegistry {
    ProcessRegistry::new(Arc::new(LinuxProcessLauncher::new()))
}

fn wait_for_output(registry: &ProcessRegistry, handle: &str, needle: &str) -> String {
    let started = Instant::now();
    let mut seen = String::new();
    while started.elapsed() < WAIT_LIMIT {
        seen.push_str(&registry.poll(handle).unwrap().output);
        if seen.contains(needle) {
            return seen;
        }
        sleep(WAIT_STEP);
    }
    panic!("never saw {needle}: {seen}");
}

fn wait_for_exit(registry: &ProcessRegistry, handle: &str) -> ProcessReport {
    let started = Instant::now();
    while started.elapsed() < WAIT_LIMIT {
        let report = registry.poll(handle).unwrap();
        if report.summary.status != ProcessStatus::Running {
            return report;
        }
        sleep(WAIT_STEP);
    }
    panic!("process never exited");
}

#[test]
fn background_process_streams_output_and_reports_exit_code() {
    if !Availability::probe().bwrap {
        return;
    }
    let work = TempDir::new().unwrap();
    let registry = registry();
    let handle = registry
        .start(
            "echo first; sleep 0.3; echo second; exit 3",
            work.path().to_path_buf(),
        )
        .unwrap();
    assert!(wait_for_output(&registry, &handle, "first").contains("first"));
    let report = wait_for_exit(&registry, &handle);
    assert_eq!(report.summary.status, ProcessStatus::Exited(Some(3)));
}

#[test]
fn killing_stops_a_long_running_process() {
    if !Availability::probe().bwrap {
        return;
    }
    let work = TempDir::new().unwrap();
    let registry = registry();
    let handle = registry
        .start("echo up; sleep 600", work.path().to_path_buf())
        .unwrap();
    wait_for_output(&registry, &handle, "up");
    let report = registry.kill(&handle).unwrap();
    assert_eq!(report.summary.status, ProcessStatus::Killed);
    registry.kill_all();
    assert!(registry.list().is_empty());
}
