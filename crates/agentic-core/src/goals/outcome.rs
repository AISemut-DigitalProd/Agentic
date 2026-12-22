use serde_json::Value;

use super::store::GoalStore;
use super::types::{Column, Goal};
use crate::delegate::{CardRef, WORKER_FAILED_MARKER, parse_output};

pub const WORKER_FAILED_REASON: &str = "Worker failed.";
const FAILURE_SEPARATOR: &str = "]: ";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CardVerdict {
    Done,
    Blocked(String),
}

pub fn card_verdict(report: &str) -> CardVerdict {
    if report.starts_with(WORKER_FAILED_MARKER) {
        return CardVerdict::Blocked(failure_reason(report));
    }
    let body = report.split_once('\n').map_or(report, |(_, rest)| rest);
    let Ok(output) = parse_output(body) else {
        return CardVerdict::Done;
    };
    match output["completed"].as_bool() {
        Some(false) => CardVerdict::Blocked(blocked_reason(&output)),
        _ => CardVerdict::Done,
    }
}

pub fn apply_card_report(
    store: &GoalStore,
    card: &CardRef,
    report: &str,
    now: u64,
) -> Result<Goal, String> {
    let column = match card_verdict(report) {
        CardVerdict::Done => Column::Done,
        CardVerdict::Blocked(_) => Column::Blocked,
    };
    store.move_card(&card.goal_id, &card.card_id, column, now)
}

fn failure_reason(report: &str) -> String {
    match report.split_once(FAILURE_SEPARATOR) {
        Some((_, error)) if !error.trim().is_empty() => error.trim().to_string(),
        _ => WORKER_FAILED_REASON.to_string(),
    }
}

fn blocked_reason(output: &Value) -> String {
    match output["blocked_reason"].as_str() {
        Some(reason) if !reason.trim().is_empty() => reason.trim().to_string(),
        _ => output["summary"].as_str().unwrap_or_default().to_string(),
    }
}
