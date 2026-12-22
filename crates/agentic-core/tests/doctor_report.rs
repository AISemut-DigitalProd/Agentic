mod doctor_support;

use agentic_core::doctor::{BROWSER_CHECK_ID, Doctor, FixKind, KEYS_CHECK_ID, apply_fix};
use agentic_core::llm::KeyState;
use doctor_support::{FakeBrowser, FakeKeys, RecordingRunner, all_commands, status};

const SECRET_TAIL: &str = "SECRETTAIL";

#[test]
fn healthy_system_has_no_failures() {
    let keys = FakeKeys {
        statuses: vec![status("a1", KeyState::Ready)],
        failing: None,
    };
    let doctor = Doctor {
        commands: &all_commands(),
        keys: &keys,
        browser: &FakeBrowser(true),
    };
    let report = doctor.run();
    assert!(report.is_healthy());
    assert!(report.failures().is_empty());
}

#[test]
fn missing_dependency_offers_install_fix() {
    let mut commands = all_commands();
    commands.0.remove("bwrap");
    let keys = FakeKeys {
        statuses: vec![status("a1", KeyState::Ready)],
        failing: None,
    };
    let doctor = Doctor {
        commands: &commands,
        keys: &keys,
        browser: &FakeBrowser(true),
    };
    let report = doctor.run();
    let failed = report.find("bwrap").expect("bwrap check");
    assert_eq!(
        failed.fix.as_ref().unwrap().kind,
        FixKind::InstallBubblewrap
    );
    assert_eq!(report.failures().len(), 1);
}

#[test]
fn failing_key_is_reported_masked_with_replace_fix() {
    let keys = FakeKeys {
        statuses: vec![
            status("a1", KeyState::Ready),
            status(SECRET_TAIL, KeyState::Ready),
        ],
        failing: Some(SECRET_TAIL),
    };
    let doctor = Doctor {
        commands: &all_commands(),
        keys: &keys,
        browser: &FakeBrowser(true),
    };
    let report = doctor.run();
    let check = report.find(KEYS_CHECK_ID).unwrap();
    assert!(!check.is_passed());
    assert!(check.detail.contains("sk-..."));
    assert_eq!(check.fix.as_ref().unwrap().kind, FixKind::ReplaceApiKey);
}

#[test]
fn rejected_key_fails_without_calling_test() {
    let keys = FakeKeys {
        statuses: vec![status("a1", KeyState::Rejected)],
        failing: None,
    };
    let doctor = Doctor {
        commands: &all_commands(),
        keys: &keys,
        browser: &FakeBrowser(true),
    };
    let report = doctor.run();
    assert!(
        report
            .find(KEYS_CHECK_ID)
            .unwrap()
            .detail
            .contains("rejected")
    );
}

#[test]
fn no_keys_fails_without_fix() {
    let keys = FakeKeys {
        statuses: Vec::new(),
        failing: None,
    };
    let doctor = Doctor {
        commands: &all_commands(),
        keys: &keys,
        browser: &FakeBrowser(true),
    };
    let report = doctor.run();
    assert!(report.find(KEYS_CHECK_ID).unwrap().fix.is_none());
}

#[test]
fn browser_failure_runs_reconnect_fix() {
    let keys = FakeKeys {
        statuses: vec![status("a1", KeyState::Ready)],
        failing: None,
    };
    let doctor = Doctor {
        commands: &all_commands(),
        keys: &keys,
        browser: &FakeBrowser(false),
    };
    let report = doctor.run();
    let check = report.find(BROWSER_CHECK_ID).unwrap();
    let runner = RecordingRunner::default();
    assert_eq!(apply_fix(&runner, check).unwrap(), "done");
    assert_eq!(*runner.0.borrow(), vec![FixKind::ReconnectBrowser]);
}

#[test]
fn apply_fix_without_fix_is_an_error() {
    let keys = FakeKeys {
        statuses: Vec::new(),
        failing: None,
    };
    let doctor = Doctor {
        commands: &all_commands(),
        keys: &keys,
        browser: &FakeBrowser(true),
    };
    let report = doctor.run();
    let runner = RecordingRunner::default();
    assert!(apply_fix(&runner, report.find(KEYS_CHECK_ID).unwrap()).is_err());
    assert!(runner.0.borrow().is_empty());
}
