#[path = "support/fake_clock.rs"]
mod fake_clock;

use std::fs;
use std::sync::Arc;

use agentic_core::estop::{
    EmergencyStop, GateVerdict, PAUSED_REPLY, PauseGate, UNSPECIFIED_REASON,
};
use agentic_core::scheduler::Scheduler;
use fake_clock::FakeClock;
use tempfile::TempDir;

const ENGAGED_AT: u64 = 1_700_000_000;

fn stop_in(dir: &TempDir) -> EmergencyStop {
    EmergencyStop::in_dir(dir.path())
}

#[test]
fn engage_records_reason_and_time() {
    let dir = TempDir::new().unwrap();
    let stop = stop_in(&dir);
    assert!(!stop.is_engaged());
    stop.engage("runaway loop", ENGAGED_AT).unwrap();
    assert!(stop.is_engaged());
    let state = stop.state().unwrap();
    assert_eq!(state.reason.as_deref(), Some("runaway loop"));
    assert_eq!(state.engaged_at, Some(ENGAGED_AT));
}

#[test]
fn engage_is_idempotent_and_keeps_first_reason() {
    let dir = TempDir::new().unwrap();
    let stop = stop_in(&dir);
    stop.engage("first", ENGAGED_AT).unwrap();
    stop.engage("second", ENGAGED_AT + 5).unwrap();
    assert_eq!(stop.state().unwrap().reason.as_deref(), Some("first"));
}

#[test]
fn blank_reason_gets_placeholder() {
    let dir = TempDir::new().unwrap();
    let stop = stop_in(&dir);
    stop.engage("  ", ENGAGED_AT).unwrap();
    assert_eq!(
        stop.state().unwrap().reason.as_deref(),
        Some(UNSPECIFIED_REASON)
    );
}

#[test]
fn corrupt_marker_still_counts_as_engaged() {
    let dir = TempDir::new().unwrap();
    let stop = stop_in(&dir);
    fs::write(dir.path().join("ESTOP"), "not json").unwrap();
    assert!(stop.is_engaged());
    let state = stop.state().unwrap();
    assert_eq!((state.reason, state.engaged_at), (None, None));
}

#[test]
fn any_marker_engages_and_disengage_removes_all() {
    let first = TempDir::new().unwrap();
    let second = TempDir::new().unwrap();
    let stop = EmergencyStop::new(vec![
        first.path().join("ESTOP"),
        second.path().join("ESTOP"),
    ]);
    fs::write(second.path().join("ESTOP"), "").unwrap();
    assert!(stop.is_engaged());
    stop.engage("x", ENGAGED_AT).unwrap();
    stop.disengage().unwrap();
    assert!(!stop.is_engaged());
    assert!(stop.state().is_none());
    stop.disengage().unwrap();
}

#[test]
fn unreadable_marker_location_fails_safe() {
    let dir = TempDir::new().unwrap();
    let blocker = dir.path().join("file");
    fs::write(&blocker, "").unwrap();
    let stop = EmergencyStop::new(vec![blocker.join("ESTOP")]);
    assert!(stop.is_engaged());
}

#[test]
fn engage_without_locations_is_an_error() {
    assert!(
        EmergencyStop::new(Vec::new())
            .engage("x", ENGAGED_AT)
            .is_err()
    );
}

#[test]
fn scheduler_hands_out_no_jobs_while_engaged() {
    let dir = TempDir::new().unwrap();
    let clock = FakeClock::at(ENGAGED_AT, 0);
    let stop = stop_in(&dir);
    let scheduler = Scheduler::new(dir.path().join("jobs.json"), Arc::new(clock.clone()))
        .with_estop(stop.clone());
    scheduler.add("every:1h", "tick").unwrap();
    clock.set(ENGAGED_AT + 7_200);
    stop.engage("halt", ENGAGED_AT).unwrap();
    assert!(scheduler.pop_due().is_none());
    assert_eq!(scheduler.list().len(), 1);
    stop.disengage().unwrap();
    assert_eq!(scheduler.pop_due().unwrap().prompt, "tick");
}

#[test]
fn gate_reports_once_per_engagement_and_rearms() {
    let dir = TempDir::new().unwrap();
    let gate = PauseGate::new(stop_in(&dir));
    assert_eq!(gate.check("gateway"), GateVerdict::Run);
    gate.stop().engage("halt", ENGAGED_AT).unwrap();
    assert_eq!(
        gate.check("gateway"),
        GateVerdict::Paused { first_report: true }
    );
    assert_eq!(
        gate.check("gateway"),
        GateVerdict::Paused {
            first_report: false
        }
    );
    assert_eq!(
        gate.check("cron"),
        GateVerdict::Paused { first_report: true }
    );
    gate.stop().disengage().unwrap();
    assert_eq!(gate.check("gateway"), GateVerdict::Run);
    gate.stop().engage("again", ENGAGED_AT).unwrap();
    assert_eq!(
        gate.check("gateway"),
        GateVerdict::Paused { first_report: true }
    );
    assert_eq!(gate.stop().paused_reply(), PAUSED_REPLY);
}
