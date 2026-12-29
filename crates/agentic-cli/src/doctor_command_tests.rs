use agentic_core::doctor::{CheckResult, DoctorReport, FixKind};

use agentic_core::doctor::BROWSER_CHECK_ID;

use crate::doctor_command::{is_healthy, render_report};

#[test]
fn renders_passed_and_failed_checks_with_fix_hint() {
    let report = DoctorReport {
        checks: vec![
            CheckResult::passed("a", "Alpha", "found".to_string()),
            CheckResult::failed(
                "b",
                "Beta",
                "missing".to_string(),
                Some(FixKind::InstallOllama),
            ),
        ],
    };
    let text = render_report(&report);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[0], "[ok] Alpha: found");
    assert_eq!(lines[1], "[fail] Beta: missing");
    assert!(lines[2].trim_start().starts_with("fix: "));
    assert_eq!(lines.len(), 3);
}

#[test]
fn renders_empty_report_as_empty_text() {
    assert_eq!(render_report(&DoctorReport::default()), "");
}

#[test]
fn browser_check_is_skipped_and_does_not_fail_the_report() {
    let report = DoctorReport {
        checks: vec![
            CheckResult::passed("a", "Alpha", "found".to_string()),
            CheckResult::failed(
                BROWSER_CHECK_ID,
                "Browser connection",
                "not connected".to_string(),
                Some(FixKind::ReconnectBrowser),
            ),
        ],
    };
    assert!(is_healthy(&report));
    let text = render_report(&report);
    assert!(text.contains("[skip] Browser connection: not applicable"));
    assert!(!text.contains("fix:"));
}
