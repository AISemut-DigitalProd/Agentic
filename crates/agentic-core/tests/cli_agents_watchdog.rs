use std::time::Duration;

use agentic_core::cli_agents::{WaitNotifier, done_notice, failed_notice};

const LABEL: &str = "CLI · Test";

fn seconds(count: u64) -> Duration {
    Duration::from_secs(count)
}

#[test]
fn silent_before_first_stage() {
    assert!(WaitNotifier::new(LABEL).notice_for(seconds(14)).is_none());
}

#[test]
fn escalates_through_stages_once_each() {
    let mut notifier = WaitNotifier::new(LABEL);
    let tired = notifier.notice_for(seconds(15)).unwrap();
    assert!(tired.line.starts_with('⏳'));
    assert!(!tired.toast);
    assert!(notifier.notice_for(seconds(16)).is_none());
    let first_nervous = notifier.notice_for(seconds(35)).unwrap();
    assert!(first_nervous.line.starts_with('⚠'));
    assert!(first_nervous.toast);
    let second_nervous = notifier.notice_for(seconds(60)).unwrap();
    assert!(second_nervous.line.starts_with('⚠'));
    assert!(second_nervous.toast);
    assert!(notifier.notice_for(seconds(89)).is_none());
}

#[test]
fn done_and_failed_notices_carry_prefixes() {
    assert!(done_notice(LABEL).line.starts_with('✓'));
    let failed = failed_notice(LABEL, "boom");
    assert!(failed.line.starts_with('✕'));
    assert!(failed.line.contains("boom"));
}
