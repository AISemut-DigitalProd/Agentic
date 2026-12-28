use super::check::{CheckResult, FixKind};
use super::ports::KeyTester;
use crate::llm::{KeyState, KeyStatus};
use crate::ui_text::{
    DOCTOR_KEY_FAILED, DOCTOR_KEY_REJECTED, DOCTOR_KEYS_LABEL, DOCTOR_KEYS_RESPONDED,
    DOCTOR_NO_KEYS, localize, render,
};

pub const KEYS_CHECK_ID: &str = "api_keys";
const MAX_ERROR_CHARS: usize = 120;

pub fn check_api_keys(tester: &dyn KeyTester) -> CheckResult {
    let statuses = tester.statuses();
    let label = localize(DOCTOR_KEYS_LABEL);
    if statuses.is_empty() {
        return CheckResult::failed(KEYS_CHECK_ID, label, localize(DOCTOR_NO_KEYS).into(), None);
    }
    let problems: Vec<String> = statuses
        .iter()
        .filter_map(|status| problem(tester, status))
        .collect();
    if problems.is_empty() {
        let count = statuses.len().to_string();
        let detail = render(DOCTOR_KEYS_RESPONDED, &[("count", &count)]);
        return CheckResult::passed(KEYS_CHECK_ID, label, detail);
    }
    CheckResult::failed(
        KEYS_CHECK_ID,
        label,
        problems.join("; "),
        Some(FixKind::ReplaceApiKey),
    )
}

fn problem(tester: &dyn KeyTester, status: &KeyStatus) -> Option<String> {
    if status.state == KeyState::Rejected {
        return Some(render(DOCTOR_KEY_REJECTED, &[("key", &status.masked)]));
    }
    let error = tester.test(&status.reference).err()?;
    let short: String = error.chars().take(MAX_ERROR_CHARS).collect();
    Some(render(
        DOCTOR_KEY_FAILED,
        &[("key", &status.masked), ("error", &short)],
    ))
}
