use agentic_core::checkpoint::{RunCheckpoint, RunStore};
use serde_json::json;
use tempfile::tempdir;

const OLDER_TASK: &str = "older";
const NEWER_TASK: &str = "newer";
const FINISHED_TASK: &str = "finished";
const OLDER_AT: u64 = 100;
const NEWER_AT: u64 = 200;
const NEWEST_AT: u64 = 300;

fn checkpoint(task: &str, at: u64, done: bool) -> RunCheckpoint {
    RunCheckpoint {
        task: task.to_string(),
        step: 3,
        messages: vec![json!({"role": "user", "content": task})],
        pending: Some(json!({"action": "click"})),
        done,
        at,
    }
}

#[test]
fn save_then_load_round_trips_every_field() {
    let dir = tempdir().unwrap();
    let store = RunStore::at(dir.path().to_path_buf());
    let path = store.new_run_file();
    let original = checkpoint(OLDER_TASK, OLDER_AT, false);
    store.save(&path, &original).unwrap();
    assert_eq!(RunStore::load(&path), Some(original));
}

#[test]
fn saving_again_overwrites_the_same_run_file() {
    let dir = tempdir().unwrap();
    let store = RunStore::at(dir.path().to_path_buf());
    let path = store.new_run_file();
    store
        .save(&path, &checkpoint(OLDER_TASK, OLDER_AT, false))
        .unwrap();
    let advanced = RunCheckpoint {
        step: 9,
        done: true,
        ..checkpoint(OLDER_TASK, NEWER_AT, true)
    };
    store.save(&path, &advanced).unwrap();
    assert_eq!(RunStore::load(&path), Some(advanced));
    assert_eq!(store.runs().len(), 1);
}

#[test]
fn loading_a_corrupt_or_missing_file_gives_nothing() {
    let dir = tempdir().unwrap();
    let store = RunStore::at(dir.path().to_path_buf());
    let corrupt = store.new_run_file();
    std::fs::write(&corrupt, "{not json").unwrap();
    assert_eq!(RunStore::load(&corrupt), None);
    assert_eq!(RunStore::load(&dir.path().join("absent.json")), None);
}

#[test]
fn latest_unfinished_skips_done_runs_and_prefers_the_newest() {
    let dir = tempdir().unwrap();
    let store = RunStore::at(dir.path().to_path_buf());
    let older = store.new_run_file();
    let newer = store.new_run_file();
    let finished = store.new_run_file();
    store
        .save(&older, &checkpoint(OLDER_TASK, OLDER_AT, false))
        .unwrap();
    store
        .save(&newer, &checkpoint(NEWER_TASK, NEWER_AT, false))
        .unwrap();
    store
        .save(&finished, &checkpoint(FINISHED_TASK, NEWEST_AT, true))
        .unwrap();
    assert_eq!(store.latest_unfinished(), Some(newer));
    let tasks: Vec<String> = store.runs().into_iter().map(|run| run.task).collect();
    assert_eq!(tasks, [FINISHED_TASK, NEWER_TASK, OLDER_TASK]);
}

#[test]
fn latest_unfinished_is_none_for_an_empty_store() {
    let dir = tempdir().unwrap();
    let store = RunStore::at(dir.path().join("missing"));
    assert_eq!(store.latest_unfinished(), None);
    assert!(store.runs().is_empty());
}

#[test]
fn store_owns_only_existing_run_files_in_its_directory() {
    let dir = tempdir().unwrap();
    let store = RunStore::at(dir.path().to_path_buf());
    let path = store.new_run_file();
    assert!(!store.owns(&path));
    store
        .save(&path, &checkpoint(OLDER_TASK, OLDER_AT, false))
        .unwrap();
    assert!(store.owns(&path));
    let stranger = dir.path().join("notes.json");
    std::fs::write(&stranger, "{}").unwrap();
    assert!(!store.owns(&stranger));
}
