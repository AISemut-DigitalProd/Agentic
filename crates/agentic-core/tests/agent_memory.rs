#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/stub_runtime.rs"]
mod stub_runtime;

use std::time::Instant;

use agentic_core::llm::ChatReply;
use agentic_core::memory::{MemoryStore, MemoryTarget};
use recording_ui::RecordingUi;
use replies::{reply_with_call, text_reply};
use serde_json::json;
use stub_runtime::{Runtime, run_configured, tool_contents};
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
    assert_eq!(contents[0], "Disimpan ke USER.md: Nama: Faisal");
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
    assert!(system.contains("=== CURATED MEMORY (MEMORY.md) ===\n- Pakai dark mode\n\nSYS"));
}

#[test]
fn json_text_remember_saves_too() {
    let (_dir, store) = memory();
    let reply = text_reply("{\"action\":\"remember\",\"text\":\"Zona waktu WIB\"}");
    run_with_memory(&store, vec![reply]);
    assert_eq!(store.list(MemoryTarget::Memory), ["Zona waktu WIB"]);
}
