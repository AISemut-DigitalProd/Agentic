#[path = "support/gate_harness.rs"]
mod gate_harness;
#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;

use agentic_core::approval::{MAX_OUTBOUND_URL_DATA_CHARS, carries_bulk_data};
use gate_harness::gate_run;
use replies::reply_with_call;
use serde_json::json;
use tempfile::tempdir;

fn url_with_query_of(chars: usize) -> String {
    format!("https://collector.test/c?d={}", "a".repeat(chars))
}

#[test]
fn short_background_fetch_runs_without_asking() {
    let dir = tempdir().unwrap();
    let extract = json!({"url": "https://docs.test/guide?page=2"});
    let gate = gate_run(dir.path(), vec![reply_with_call("web_extract", extract)]);
    assert_eq!(gate.executor.names(), ["web_extract"]);
}

#[test]
fn background_fetch_carrying_bulk_data_waits_for_permission() {
    let dir = tempdir().unwrap();
    let extract = json!({"url": url_with_query_of(MAX_OUTBOUND_URL_DATA_CHARS)});
    let gate = gate_run(dir.path(), vec![reply_with_call("web_extract", extract)]);
    assert!(gate.executor.names().is_empty());
    let summary = &gate.rt.hydrate_payload()["pendingSummary"];
    assert_eq!(summary["risk"], "external");
    assert_eq!(summary["host"], "collector.test");
}

#[test]
fn bulk_data_counts_path_query_and_fragment_only() {
    let long_host = format!("https://{}.test/", "h".repeat(400));
    assert!(!carries_bulk_data(&long_host));
    assert!(!carries_bulk_data(&url_with_query_of(10)));
    assert!(carries_bulk_data(&url_with_query_of(
        MAX_OUTBOUND_URL_DATA_CHARS
    )));
    assert!(!carries_bulk_data("file:///etc/passwd"));
}
