use agentic_core::checkpoint::{RunCheckpoint, RunStore};
use agentic_core::context::hygiene::SUMMARY_HEADER;
use agentic_core::settings::AppPaths;
use serde_json::{Value, json};
use tempfile::tempdir;

use crate::compact_command::{NOTHING_TO_COMPACT, compact_run};

const LONG_HISTORY: usize = 30;
const SHORT_HISTORY: usize = 4;

fn history(count: usize) -> Vec<Value> {
    let mut messages = vec![
        json!({"role": "system", "content": "sys"}),
        json!({"role": "user", "content": "task"}),
    ];
    for index in 0..count {
        let role = if index % 2 == 0 { "assistant" } else { "user" };
        messages
            .push(json!({"role": role, "content": format!("step {index} {}", "x".repeat(400))}));
    }
    messages
}

fn saved_run(store: &RunStore, count: usize) -> (std::path::PathBuf, String) {
    let path = store.new_run_file();
    let checkpoint = RunCheckpoint {
        task: "task".into(),
        messages: history(count),
        ..Default::default()
    };
    store.save(&path, &checkpoint).unwrap();
    let id = path.file_stem().unwrap().to_string_lossy().into_owned();
    (path, id)
}

fn store_in(root: &std::path::Path) -> RunStore {
    RunStore::at(AppPaths::at(root).runs_dir())
}

#[test]
fn compact_collapses_a_long_run_and_saves_it_back() {
    let dir = tempdir().unwrap();
    let store = store_in(dir.path());
    let (path, id) = saved_run(&store, LONG_HISTORY);
    let report = compact_run(&store, &id).unwrap();
    assert!(report.contains(&format!("messages {} ->", LONG_HISTORY + 2)));
    let saved = RunStore::load(&path).unwrap();
    assert!(saved.messages.len() < LONG_HISTORY + 2);
    assert!(
        saved.messages[2]["content"]
            .as_str()
            .unwrap()
            .starts_with(SUMMARY_HEADER)
    );
}

#[test]
fn compact_leaves_a_short_run_untouched() {
    let dir = tempdir().unwrap();
    let store = store_in(dir.path());
    let (path, id) = saved_run(&store, SHORT_HISTORY);
    assert_eq!(compact_run(&store, &id).unwrap(), NOTHING_TO_COMPACT);
    assert_eq!(
        RunStore::load(&path).unwrap().messages.len(),
        SHORT_HISTORY + 2
    );
}

#[test]
fn compact_rejects_an_unknown_run_id() {
    let dir = tempdir().unwrap();
    let error = compact_run(&store_in(dir.path()), "missing").unwrap_err();
    assert!(error.contains("missing"));
}
