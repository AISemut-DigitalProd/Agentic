use agentic_core::doctor::{CheckResult, DoctorReport, FixKind};

use crate::doctor_command::render_report;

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
