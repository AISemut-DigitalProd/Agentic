use agentic_core::agent::ObservationStore;
use agentic_core::context::hygiene::{
    HISTORY_BUDGET_CHARS, PINNED_HEAD, SUMMARY_HEADER, TOOL_COMPACT_BLOCK,
    TOOL_COMPACT_PRESSURE_CHARS, TOOL_RESULT_KEEP_CHARS, collapse_history, compact_tool_results,
    deterministic_summary, history_split, needs_history_compression, summary_request,
};
use serde_json::{Value, json};

const KEEP_TAIL: usize = 4;
const SHORT_HISTORY: usize = 6;
const LONG_HISTORY: usize = 40;
const BULKY_GIST: &str = "Judul halaman: Laporan";

fn base() -> Vec<Value> {
    vec![
        json!({ "role": "system", "content": "sys" }),
        json!({ "role": "user", "content": "tugas" }),
    ]
}

fn bulky_text() -> String {
    format!("{BULKY_GIST}\n{}", "x".repeat(TOOL_RESULT_KEEP_CHARS))
}

fn with_tool_results(count: usize) -> Vec<Value> {
    let mut messages = base();
    for _ in 0..count {
        messages.push(json!({ "role": "assistant", "content": "lihat" }));
        messages.push(json!({ "role": "tool", "content": bulky_text() }));
    }
    for _ in 0..KEEP_TAIL {
        messages.push(json!({ "role": "assistant", "content": "lanjut" }));
    }
    messages
}

fn chatter(count: usize) -> Vec<Value> {
    let mut messages = base();
    for index in 0..count {
        messages.push(json!({ "role": "assistant", "content": format!("langkah {index}") }));
    }
    messages
}

#[test]
fn bulky_tool_results_are_compacted_as_one_block() {
    let mut messages = with_tool_results(TOOL_COMPACT_BLOCK);
    let mut store = ObservationStore::default();
    let compacted = compact_tool_results(&mut messages, &mut store, KEEP_TAIL);
    assert_eq!(compacted, TOOL_COMPACT_BLOCK);
    let stub = messages[3]["content"].as_str().unwrap();
    assert!(stub.starts_with("[obs#1]") && stub.contains(BULKY_GIST));
    assert_eq!(store.get("obs#1"), Some(bulky_text().as_str()));
}

#[test]
fn compacted_history_stays_byte_stable_on_the_next_pass() {
    let mut messages = with_tool_results(TOOL_COMPACT_BLOCK);
    let mut store = ObservationStore::default();
    compact_tool_results(&mut messages, &mut store, KEEP_TAIL);
    let snapshot = messages.clone();
    assert_eq!(
        compact_tool_results(&mut messages, &mut store, KEEP_TAIL),
        0
    );
    assert_eq!(messages, snapshot);
}

#[test]
fn fewer_than_a_block_of_bulky_results_is_left_alone() {
    let mut messages = with_tool_results(TOOL_COMPACT_BLOCK - 1);
    let snapshot = messages.clone();
    let mut store = ObservationStore::default();
    assert_eq!(
        compact_tool_results(&mut messages, &mut store, KEEP_TAIL),
        0
    );
    assert_eq!(messages, snapshot);
}

#[test]
fn history_compression_triggers_on_count_or_size() {
    assert!(!needs_history_compression(&chatter(SHORT_HISTORY)));
    assert!(needs_history_compression(&chatter(LONG_HISTORY)));
    let mut heavy = base();
    heavy.push(json!({ "role": "user", "content": "y".repeat(HISTORY_BUDGET_CHARS + 1) }));
    assert!(needs_history_compression(&heavy));
}

#[test]
fn collapse_keeps_head_and_tail_around_the_summary() {
    let mut messages = chatter(LONG_HISTORY);
    let total = messages.len();
    let split = history_split(&messages, KEEP_TAIL).unwrap();
    collapse_history(&mut messages, split, "ringkasan model");
    assert_eq!(messages.len(), PINNED_HEAD + 1 + total - split);
    assert_eq!(messages[1]["content"], "tugas");
    let summary = messages[PINNED_HEAD]["content"].as_str().unwrap();
    assert_eq!(summary, format!("{SUMMARY_HEADER}\nringkasan model"));
}

#[test]
fn short_history_has_no_split() {
    assert_eq!(history_split(&chatter(SHORT_HISTORY), KEEP_TAIL), None);
}

#[test]
fn earlier_summary_is_carried_in_full() {
    let earlier = "- poin lama yang panjang sekali";
    let middle = vec![json!({ "role": "user", "content": format!("{SUMMARY_HEADER}\n{earlier}") })];
    assert_eq!(deterministic_summary(&middle), earlier);
}

#[test]
fn summary_request_keeps_observation_ids() {
    let middle = vec![json!({ "role": "tool", "content": "[obs#7] Judul … recall" })];
    let request = summary_request(&middle);
    assert_eq!(request[0]["role"], "system");
    assert!(request[1]["content"].as_str().unwrap().contains("[obs#7]"));
}

#[test]
fn giant_tool_result_compacts_immediately_under_byte_pressure() {
    let mut messages = base();
    messages.push(json!({ "role": "assistant", "content": "read" }));
    messages.push(json!({
        "role": "tool",
        "content": format!("Big dump\n{}", "z".repeat(TOOL_COMPACT_PRESSURE_CHARS))
    }));
    for _ in 0..KEEP_TAIL {
        messages.push(json!({ "role": "assistant", "content": "next" }));
    }
    let mut store = ObservationStore::default();
    assert_eq!(compact_tool_results(&mut messages, &mut store, KEEP_TAIL), 1);
    assert!(messages[3]["content"].as_str().unwrap().starts_with("[obs#1]"));
}
