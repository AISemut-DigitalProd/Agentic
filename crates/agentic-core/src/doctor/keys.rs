use super::check::{CheckResult, FixKind};
use super::ports::KeyTester;
use crate::llm::{KeyState, KeyStatus};

pub const KEYS_CHECK_ID: &str = "api_keys";
const KEYS_LABEL: &str = "API keys";
const MAX_ERROR_CHARS: usize = 120;
const NO_KEYS: &str = "No API keys are configured";

pub fn check_api_keys(tester: &dyn KeyTester) -> CheckResult {
    let statuses = tester.statuses();
    if statuses.is_empty() {
        return CheckResult::failed(KEYS_CHECK_ID, KEYS_LABEL, NO_KEYS.into(), None);
    }
    let problems: Vec<String> = statuses
        .iter()
        .filter_map(|status| problem(tester, status))
        .collect();
    if problems.is_empty() {
        let detail = format!("{} key(s) responded", statuses.len());
        return CheckResult::passed(KEYS_CHECK_ID, KEYS_LABEL, detail);
    }
    CheckResult::failed(
        KEYS_CHECK_ID,
        KEYS_LABEL,
        problems.join("; "),
        Some(FixKind::ReplaceApiKey),
    )
}

fn problem(tester: &dyn KeyTester, status: &KeyStatus) -> Option<String> {
    if status.state == KeyState::Rejected {
        return Some(format!("{} was rejected", status.masked));
    }
    let error = tester.test(&status.reference).err()?;
    let short: String = error.chars().take(MAX_ERROR_CHARS).collect();
    Some(format!("{} failed: {short}", status.masked))
}
