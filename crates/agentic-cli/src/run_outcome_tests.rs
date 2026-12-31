use serde_json::Value;

use crate::drive::{MODEL_UNAVAILABLE, NEEDS_INPUT, RUN_CANCELLED, RUN_PAUSED};
use crate::run_outcome::*;

fn failure(message: &str) -> Result<String, String> {
    Err(message.to_string())
}

#[test]
fn exit_codes_match_each_failure_kind() {
    let cases = [
        (format!("{NEEDS_INPUT}which file?"), 2),
        ("the model was unavailable: quota".to_string(), 3),
        ("the run paused: waiting".to_string(), 4),
        ("run cancelled".to_string(), 130),
        ("run ended without a final answer".to_string(), 1),
        ("anything else".to_string(), 1),
    ];
    for (message, code) in cases {
        assert_eq!(build_report(Err(message), false).exit_code, code);
    }
}

#[test]
fn no_models_counts_as_model_unavailable() {
    let report = build_report(failure(agentic_core::llm::NO_MODELS_ERROR), false);
    assert_eq!(report.exit_code, 3);
}

#[test]
fn plain_success_prints_answer_to_stdout() {
    let report = build_report(Ok("42".into()), false);
    assert_eq!(report.stdout.as_deref(), Some("42"));
    assert_eq!(report.stderr, None);
    assert_eq!(report.exit_code, 0);
}

#[test]
fn plain_failure_prints_message_to_stderr() {
    let report = build_report(failure("boom"), false);
    assert_eq!(report.stdout, None);
    assert_eq!(report.stderr.as_deref(), Some("boom"));
    assert_eq!(report.exit_code, 1);
}

#[test]
fn json_success_reports_status_answer_and_code() {
    let report = build_report(Ok("done".into()), true);
    let body: Value = serde_json::from_str(&report.stdout.unwrap()).unwrap();
    assert_eq!(body["status"], "success");
    assert_eq!(body["answer"], "done");
    assert_eq!(body["exit_code"], 0);
    assert_eq!(report.stderr, None);
}

#[test]
fn json_failure_keeps_stdout_machine_readable() {
    let report = build_report(failure("run cancelled"), true);
    let body: Value = serde_json::from_str(&report.stdout.unwrap()).unwrap();
    assert_eq!(body["status"], "cancelled");
    assert_eq!(body["exit_code"], 130);
    assert_eq!(report.exit_code, 130);
}

#[test]
fn drive_prefixes_map_to_their_statuses() {
    assert_eq!(
        RunStatus::from_error(&format!("{MODEL_UNAVAILABLE}quota")),
        RunStatus::ModelUnavailable
    );
    assert_eq!(
        RunStatus::from_error(&format!("{RUN_PAUSED}waiting")),
        RunStatus::Paused
    );
    assert_eq!(RunStatus::from_error(RUN_CANCELLED), RunStatus::Cancelled);
}
