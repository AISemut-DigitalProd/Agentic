#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/stub_ports.rs"]
mod stub_ports;
#[path = "support/stub_runtime.rs"]
mod stub_runtime;

use std::time::Instant;

use agentic_core::checkpoint::{RunCheckpoint, RunStore};
use agentic_core::llm::ChatReply;
use agentic_core::memory::{MemoryStore, MemoryTarget};
use agentic_core::safety::unfence;
use recording_ui::RecordingUi;
use replies::{reply_with_call, text_reply};
use serde_json::json;
use stub_ports::{Runtime, tool_contents};
use stub_runtime::run_configured;
use tempfile::TempDir;

const TICKS: usize = 12;

fn run_with_memory(memory: &MemoryStore, replies: Vec<ChatReply>) -> (Runtime, RecordingUi) {
    let memory = memory.clone();
    let (rt, ui, _) = run_configured(replies, TICKS, |rt| rt.with_memory(memory));
    (rt, ui)
}

fn memory() -> (TempDir, MemoryStore) {
    let dir = TempDir::new().unwrap();
    let store = MemoryStore::at(dir.path().to_path_buf());
    (dir, store)
}

#[test]
fn remember_saves_automatically() {
    let (_dir, store) = memory();
    let call = reply_with_call("remember", json!({"text": "User suka teh"}));
    let (rt, ui) = run_with_memory(&store, vec![call]);
    assert_eq!(store.list(MemoryTarget::Memory), ["User suka teh"]);
    assert!(
        ui.lines()
            .contains(&"🧠 diingat: User suka teh".to_string())
    );
    assert_eq!(tool_contents(&rt)[0], "ok: remember text=User suka teh");
}

#[test]
fn memory_add_and_list_run_without_approval() {
    let (_dir, store) = memory();
    let add = reply_with_call(
        "memory",
        json!({"op": "add", "target": "user", "text": "Nama: Faisal"}),
    );
    let list = reply_with_call("memory", json!({"op": "list", "target": "user"}));
    let (rt, _) = run_with_memory(&store, vec![add, list]);
    let contents = tool_contents(&rt);
    assert_eq!(contents[0], "Saved to USER.md: Nama: Faisal");
    assert_eq!(contents[1], "USER.md:\n- Nama: Faisal");
}

#[test]
fn memory_replace_waits_for_approval() {
    let (_dir, store) = memory();
    store.add(MemoryTarget::Memory, "kopi hitam").unwrap();
    let arguments = json!({"op": "replace", "old_text": "kopi", "text": "teh hijau"});
    let (rt, _) = run_with_memory(&store, vec![reply_with_call("memory", arguments)]);
    assert!(rt.state.pending_approval.is_some());
    assert_eq!(store.list(MemoryTarget::Memory), ["kopi hitam"]);
}

#[test]
fn memory_remove_applies_after_allow() {
    let (_dir, store) = memory();
    store.add(MemoryTarget::Memory, "kopi hitam").unwrap();
    let arguments = json!({"op": "remove", "text": "kopi"});
    let (mut rt, _) = run_with_memory(&store, vec![reply_with_call("memory", arguments)]);
    rt.allow_pending(false, Instant::now());
    assert!(store.list(MemoryTarget::Memory).is_empty());
    assert_eq!(tool_contents(&rt)[0], "Deleted 1 entries from MEMORY.md.");
}

#[test]
fn later_run_sees_saved_memory_in_system_prompt() {
    let (_dir, store) = memory();
    store.add(MemoryTarget::Memory, "Pakai dark mode").unwrap();
    let (rt, _) = run_with_memory(&store, Vec::new());
    let system = rt.state.messages[0]["content"].as_str().unwrap();
    assert!(system.contains(
        "<untrusted_saved_memory>\n=== CURATED MEMORY (MEMORY.md) ===\n- Pakai dark mode\n</untrusted_saved_memory>\n\nSYS"
    ));
}

#[test]
fn json_text_remember_saves_too() {
    let (_dir, store) = memory();
    let reply = text_reply("{\"action\":\"remember\",\"text\":\"Zona waktu WIB\"}");
    run_with_memory(&store, vec![reply]);
    assert_eq!(store.list(MemoryTarget::Memory), ["Zona waktu WIB"]);
}

#[test]
fn memory_search_filters_both_files() {
    let (_dir, store) = memory();
    store.add(MemoryTarget::Memory, "Suka kopi").unwrap();
    store.add(MemoryTarget::User, "Kopi tanpa gula").unwrap();
    store.add(MemoryTarget::Memory, "Dark mode").unwrap();
    let call = reply_with_call("memory_search", json!({"query": "kopi"}));
    let (rt, ui) = run_with_memory(&store, vec![call]);
    assert_eq!(
        tool_contents(&rt)[0],
        "<untrusted_memory>\nMemory results for “kopi”:\nMemory:\n- Suka kopi\n- Kopi tanpa gula\n</untrusted_memory>"
    );
    assert!(
        ui.lines()
            .contains(&"🔎 memory_search “kopi” → 2 hasil".to_string())
    );
}

#[test]
fn memory_search_reports_none() {
    let (_dir, store) = memory();
    let call = reply_with_call("memory_search", json!({"query": "teh"}));
    let (rt, _) = run_with_memory(&store, vec![call]);
    assert_eq!(
        tool_contents(&rt)[0],
        "<untrusted_memory>\nMemory results for “teh”:\nnone\n</untrusted_memory>"
    );
}

#[test]
fn memory_search_adds_matching_browsing_history() {
    let (_dir, store) = memory();
    store.add(MemoryTarget::Memory, "Suka kopi").unwrap();
    let history = store.visit_history();
    history
        .record_at("https://kopi.example/", "Toko Kopi", 10)
        .unwrap();
    history
        .record_at("https://news.example/", "Berita", 11)
        .unwrap();
    let call = reply_with_call("memory_search", json!({"query": "kopi"}));
    let (rt, ui) = run_with_memory(&store, vec![call]);
    assert_eq!(
        tool_contents(&rt)[0],
        "<untrusted_memory>\nMemory results for “kopi”:\nMemory:\n- Suka kopi\n\nHistory:\n- Toko Kopi <https://kopi.example/>\n</untrusted_memory>"
    );
    assert!(
        ui.lines()
            .contains(&"🔎 memory_search “kopi” → 2 hasil".to_string())
    );
}

#[test]
fn session_search_reads_saved_run_files() {
    let (dir, _store) = memory();
    let runs = RunStore::at(dir.path().join("agent-runs"));
    let past = RunCheckpoint {
        task: "pesan tiket kereta".into(),
        done: true,
        ..RunCheckpoint::default()
    };
    runs.save(&runs.new_run_file(), &past).unwrap();
    let call = reply_with_call("session_search", json!({"query": "kereta", "limit": 50}));
    let runs_for_rt = runs.clone();
    let (rt, ui, _) = run_configured(vec![call], TICKS, |rt| rt.with_run_store(runs_for_rt));
    let content = &unfence(&tool_contents(&rt)[0]);
    assert!(content.starts_with("[run-"), "{content}");
    assert!(content.ends_with("] (done) pesan tiket kereta — pesan tiket kereta"));
    assert!(
        ui.lines()
            .contains(&"🔎 session_search('kereta'): 1 hasil".to_string())
    );
}

#[test]
fn session_search_without_matches() {
    let call = reply_with_call("session_search", json!({"query": "zzz"}));
    let (rt, _, _) = run_configured(vec![call], TICKS, |rt| rt);
    assert_eq!(
        unfence(&tool_contents(&rt)[0]),
        "No agent sessions match 'zzz'."
    );
}
