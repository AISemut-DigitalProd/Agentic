#[path = "support/session_runs.rs"]
mod session_runs;

use std::fs;

use agentic_core::checkpoint::{INDEX_FILE, RunCheckpoint, SNIPPET_CHARS};
use serde_json::json;
use session_runs::{assistant, continued_lineage, empty_store, run_id, save_run, system, user};

#[test]
fn search_ranks_message_hits_with_position_and_status() {
    let (_dir, store) = empty_store();
    let path = save_run(
        &store,
        "tiket kereta",
        vec![system(), user("cari harga tiket kereta Bandung")],
        true,
        10,
    );
    let tool = json!({"role": "tool", "tool_call_id": "c", "content": "Cuaca Jakarta cerah"});
    save_run(&store, "cek cuaca", vec![system(), tool], false, 20);
    let hits = store.search("Tiket BANDUNG", 5).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].id, run_id(&path));
    assert_eq!(hits[0].status, "done");
    assert_eq!(hits[0].role, "user");
    assert_eq!(hits[0].position, Some(1));
    assert_eq!(hits[0].snippet, "cari harga tiket kereta Bandung");
    assert_eq!(store.search("cuaca", 5).unwrap()[0].status, "unfinished");
    assert!(store.dir().join(INDEX_FILE).is_file());
}

#[test]
fn search_skips_system_prompt_and_blank_queries() {
    let (_dir, store) = empty_store();
    save_run(&store, "tiket", vec![system(), user("halo")], true, 1);
    assert!(store.search("selalu", 5).unwrap().is_empty());
    assert!(store.search("  ", 5).unwrap().is_empty());
    assert!(store.search("\"*", 5).unwrap().is_empty());
}

#[test]
fn search_matches_task_prefix_and_falls_back_to_any_term() {
    let (_dir, store) = empty_store();
    save_run(&store, "pesan tiket kereta", Vec::new(), true, 1);
    let hits = store.search("kere", 5).unwrap();
    assert_eq!(hits[0].role, "task");
    assert_eq!(hits[0].position, None);
    assert_eq!(store.search("kereta pesawat", 5).unwrap().len(), 1);
}

#[test]
fn search_dedupes_continued_sessions_into_one_lineage() {
    let (_dir, store) = empty_store();
    let (first, second) = continued_lineage(&store);
    save_run(
        &store,
        "liburan Bali lain",
        vec![system(), user("liburan Bali lain")],
        true,
        30,
    );
    let bali = store.search("Bali Juli", 5).unwrap();
    assert_eq!(bali.len(), 1);
    assert_eq!(bali[0].id, first);
    assert_eq!(bali[0].lineage, first);
    assert_eq!(bali[0].lineage_runs, 2);
    let hotel = store.search("hotel Ubud", 5).unwrap();
    assert_eq!(hotel.len(), 1);
    assert_eq!(hotel[0].id, second);
    assert_eq!(hotel[0].lineage, first);
    let any_bali = store.search("Bali", 5).unwrap();
    assert_eq!(any_bali.len(), 2);
    assert_eq!(store.search("Bali", 1).unwrap().len(), 1);
}

#[test]
fn index_follows_changed_and_removed_run_files() {
    let (_dir, store) = empty_store();
    let path = save_run(&store, "catatan", vec![user("catatan")], false, 1);
    assert!(store.search("durian", 5).unwrap().is_empty());
    let updated = vec![user("catatan"), assistant("durian sedang musim")];
    let checkpoint = RunCheckpoint {
        task: "catatan".into(),
        messages: updated,
        at: 1,
        ..Default::default()
    };
    store.save(&path, &checkpoint).unwrap();
    assert_eq!(store.search("durian", 5).unwrap()[0].position, Some(1));
    fs::remove_file(&path).unwrap();
    assert!(store.search("durian", 5).unwrap().is_empty());
}

#[test]
fn snippet_is_capped_and_missing_dir_is_empty() {
    let (_dir, store) = empty_store();
    assert!(store.search("kata", 5).unwrap().is_empty());
    assert!(!store.dir().exists());
    let long = format!("kata {}", "x".repeat(400));
    save_run(&store, "panjang", vec![user(&long)], true, 1);
    let hit = &store.search("kata", 5).unwrap()[0];
    assert_eq!(hit.snippet.chars().count(), SNIPPET_CHARS);
}
