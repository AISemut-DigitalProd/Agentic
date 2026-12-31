use agentic_core::doctor::{BROWSER_CHECK_ID, CheckResult, DoctorReport};
use agentic_core::settings::{AppPaths, load_secrets, load_settings};
use agentic_linux::doctor::{configured_key_statuses, run_local_doctor};

const PASSED_MARK: &str = "ok";
const FAILED_MARK: &str = "fail";
const SKIPPED_MARK: &str = "skip";
const BROWSER_NOT_APPLICABLE: &str =
    "not applicable in the CLI, the browser exists only in the desktop app";
const UNHEALTHY_MESSAGE: &str = "doctor found problems";

pub fn render_report(report: &DoctorReport) -> String {
    report
        .checks
        .iter()
        .map(render_check)
        .collect::<Vec<_>>()
        .join("\n")
}

fn is_skipped(check: &CheckResult) -> bool {
    check.id == BROWSER_CHECK_ID
}

pub(crate) fn is_healthy(report: &DoctorReport) -> bool {
    report
        .checks
        .iter()
        .all(|check| is_skipped(check) || check.is_passed())
}

fn render_check(check: &CheckResult) -> String {
    if is_skipped(check) {
        return format!("[{SKIPPED_MARK}] {}: {BROWSER_NOT_APPLICABLE}", check.label);
    }
    let mark = if check.is_passed() {
        PASSED_MARK
    } else {
        FAILED_MARK
    };
    let line = format!("[{mark}] {}: {}", check.label, check.detail);
    match &check.fix {
        Some(fix) if !check.is_passed() => format!("{line}\n     fix: {}", fix.description),
        _ => line,
    }
}

pub fn run_doctor() -> Result<String, String> {
    let paths = AppPaths::from_env();
    let settings = load_settings(&paths);
    let keys = configured_key_statuses(&settings, &load_secrets(&paths));
    let report = run_local_doctor(keys, false);
    let text = render_report(&report);
    if is_healthy(&report) {
        return Ok(text);
    }
    println!("{text}");
    Err(UNHEALTHY_MESSAGE.to_string())
}
