#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/session_runs.rs"]
mod session_runs;
#[path = "support/stub_ports.rs"]
mod stub_ports;
#[path = "support/stub_runtime.rs"]
mod stub_runtime;

use agentic_core::checkpoint::RunStore;
use agentic_core::safety::unfence;
use recording_ui::RecordingUi;
use replies::{reply_with_call, text_reply};
use serde_json::{Value, json};
use session_runs::{continued_lineage, empty_store};
use stub_ports::tool_contents;
use stub_runtime::run_configured;

const TICKS: usize = 12;
const FINAL_ANSWER: &str = "selesai";

fn call(store: &RunStore, arguments: Value) -> (String, RecordingUi) {
    let reply = reply_with_call("session_search", arguments);
    let runs = store.clone();
    let (rt, ui, _) = run_configured(vec![reply, text_reply(FINAL_ANSWER)], TICKS, |rt| {
        rt.with_run_store(runs)
    });
    (unfence(&tool_contents(&rt)[0]), ui)
}

#[test]
fn search_mode_marks_message_and_lineage() {
    let (_dir, store) = empty_store();
    let (first, _) = continued_lineage(&store);
    let (content, ui) = call(&store, json!({"query": "Juli"}));
    assert!(
        content.starts_with(&format!("[{first} #2] (done, 2 chained sessions) ")),
        "{content}"
    );
    assert!(
        ui.lines()
            .contains(&"🔎 session_search('Juli'): 1 hasil".to_string())
    );
}

#[test]
fn browse_mode_without_arguments() {
    let (_dir, store) = empty_store();
    let (_, second) = continued_lineage(&store);
    let (content, _) = call(&store, json!({}));
    let expected = format!("[{second}] (done, 2 chained sessions) cari hotel murah di Ubud");
    assert!(content.lines().any(|line| line == expected), "{content}");
    assert!(!content.contains("rencana liburan ke Bali"), "{content}");
}

#[test]
fn read_mode_with_session_id() {
    let (_dir, store) = empty_store();
    let (first, _) = continued_lineage(&store);
    let (content, _) = call(&store, json!({"session_id": first}));
    let lines: Vec<&str> = content.lines().collect();
    assert_eq!(
        lines,
        [
            format!("Session [{first}] (done) rencana liburan ke Bali — 2 of 2 messages shown.")
                .as_str(),
            "#1 user: rencana liburan ke Bali",
            "#2 assistant: Bali paling bagus dikunjungi bulan Juli",
        ]
    );
    let (missing, _) = call(&store, json!({"session_id": "run-404"}));
    assert_eq!(missing, "Session 'run-404' not found.");
}

#[test]
fn scroll_mode_with_around_message() {
    let (_dir, store) = empty_store();
    let (_, second) = continued_lineage(&store);
    let arguments = json!({"session_id": second, "around_message": 3, "window": 1});
    let (content, ui) = call(&store, arguments);
    let lines: Vec<&str> = content.lines().skip(1).collect();
    assert_eq!(
        lines,
        [
            "#2 assistant: Bali paling bagus dikunjungi bulan Juli",
            "#3 user: cari hotel murah di Ubud",
            "#4 assistant: Hotel murah di Ubud mulai 300 ribu",
        ]
    );
    assert!(
        ui.lines()
            .contains(&format!("🔎 session_search: {second} sekitar #3"))
    );
}
