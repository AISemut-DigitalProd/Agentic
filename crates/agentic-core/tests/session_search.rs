use agentic_core::checkpoint::{RunCheckpoint, RunStore, SNIPPET_CHARS, SessionHit};
use serde_json::json;
use tempfile::TempDir;

fn save(store: &RunStore, task: &str, messages: Vec<serde_json::Value>, done: bool, at: u64) {
    let path = store.new_run_file();
    let checkpoint = RunCheckpoint {
        task: task.into(),
        messages,
        done,
        at,
        ..RunCheckpoint::default()
    };
    store.save(&path, &checkpoint).unwrap();
}

fn store_with_runs() -> (TempDir, RunStore) {
    let dir = TempDir::new().unwrap();
    let store = RunStore::at(dir.path().join("agent-runs"));
    let system = json!({"role": "system", "content": "harga tiket kereta selalu"});
    let user = json!({"role": "user", "content": "cari harga tiket kereta Bandung"});
    save(&store, "tiket kereta", vec![system.clone(), user], true, 10);
    let tool = json!({"role": "tool", "tool_call_id": "c", "content": "Cuaca Jakarta cerah"});
    save(&store, "cek cuaca", vec![system, tool], false, 20);
    (dir, store)
}

#[test]
fn finds_runs_where_one_message_has_every_term() {
    let (_dir, store) = store_with_runs();
    let hits = store.search("Tiket BANDUNG", 5);
    assert_eq!(hits.len(), 1);
    let SessionHit {
        id,
        task,
        status,
        snippet,
    } = &hits[0];
    assert!(id.starts_with("run-"));
    assert_eq!(task, "tiket kereta");
    assert_eq!(status, "done");
    assert_eq!(snippet, "cari harga tiket kereta Bandung");
}

#[test]
fn ignores_system_prompt_text() {
    let (_dir, store) = store_with_runs();
    let hits = store.search("selalu", 5);
    assert!(hits.is_empty());
}

#[test]
fn falls_back_to_task_and_orders_newest_first() {
    let (_dir, store) = store_with_runs();
    let hits = store.search("cuaca", 5);
    assert_eq!(hits[0].status, "unfinished");
    let both = store.search("e", 5);
    assert_eq!(
        both.iter().map(|h| h.task.as_str()).collect::<Vec<_>>(),
        ["cek cuaca", "tiket kereta"]
    );
    assert_eq!(store.search("e", 1).len(), 1);
    assert!(store.search("  ", 5).is_empty());
}

#[test]
fn snippet_is_capped() {
    let dir = TempDir::new().unwrap();
    let store = RunStore::at(dir.path().to_path_buf());
    let long = format!("kata {}", "x".repeat(400));
    save(
        &store,
        "panjang",
        vec![json!({"role": "user", "content": long})],
        true,
        1,
    );
    let hit = &store.search("kata", 5)[0];
    assert_eq!(hit.snippet.chars().count(), SNIPPET_CHARS);
}
