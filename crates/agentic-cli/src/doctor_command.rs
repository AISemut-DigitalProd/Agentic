use agentic_core::doctor::{CheckResult, DoctorReport};
use agentic_linux::doctor::run_local_doctor;

const PASSED_MARK: &str = "ok";
const FAILED_MARK: &str = "fail";
const UNHEALTHY_MESSAGE: &str = "doctor found problems";

pub fn render_report(report: &DoctorReport) -> String {
    report
        .checks
        .iter()
        .map(render_check)
        .collect::<Vec<_>>()
        .join("\n")
}

fn render_check(check: &CheckResult) -> String {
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
    let report = run_local_doctor(Vec::new(), false);
    let text = render_report(&report);
    if report.is_healthy() {
        return Ok(text);
    }
    println!("{text}");
    Err(UNHEALTHY_MESSAGE.to_string())
}
