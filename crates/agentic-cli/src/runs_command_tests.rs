use agentic_core::checkpoint::{RunCheckpoint, RunStore};
use agentic_core::settings::AppPaths;
use tempfile::tempdir;

use crate::resume_target::ResumeTarget;
use crate::runs_command::{NO_RUNS, RUNS_LIMIT, list_runs};

fn save(store: &RunStore, task: &str, at: u64, done: bool) -> std::path::PathBuf {
    let path = store.new_run_file();
    let checkpoint = RunCheckpoint {
        task: task.into(),
        step: 3,
        messages: Vec::new(),
        pending: None,
        done,
        at,
    };
    store.save(&path, &checkpoint).unwrap();
    path
}

fn store_in(root: &std::path::Path) -> RunStore {
    RunStore::at(AppPaths::at(root).runs_dir())
}

#[test]
fn empty_store_reports_no_runs() {
    let dir = tempdir().unwrap();
    assert_eq!(list_runs(&store_in(dir.path())), NO_RUNS);
}

#[test]
fn runs_are_listed_newest_first_with_id_state_and_task() {
    let dir = tempdir().unwrap();
    let store = store_in(dir.path());
    let older = save(&store, "older task", 100, true);
    let newer = save(&store, "newer   task", 200, false);
    let listing = list_runs(&store);
    let lines: Vec<&str> = listing.lines().collect();
    let newer_id = newer.file_stem().unwrap().to_string_lossy();
    let older_id = older.file_stem().unwrap().to_string_lossy();
    assert_eq!(lines[0], format!("{newer_id}\topen\t3\tnewer task"));
    assert_eq!(lines[1], format!("{older_id}\tdone\t3\tolder task"));
}

#[test]
fn listing_is_capped() {
    let dir = tempdir().unwrap();
    let store = store_in(dir.path());
    for index in 0..RUNS_LIMIT + 5 {
        save(&store, "task", index as u64, true);
    }
    assert_eq!(list_runs(&store).lines().count(), RUNS_LIMIT);
}

#[test]
fn targets_resolve_by_id_with_or_without_prefix_and_latest() {
    let dir = tempdir().unwrap();
    let store = store_in(dir.path());
    save(&store, "old", 100, true);
    let newest = save(&store, "new", 200, true);
    let id = newest.file_stem().unwrap().to_string_lossy().into_owned();
    let bare = id.trim_start_matches("run-").to_string();
    assert_eq!(ResumeTarget::Latest.resolve(&store), Some(newest.clone()));
    assert_eq!(ResumeTarget::Id(id).resolve(&store), Some(newest.clone()));
    assert_eq!(ResumeTarget::Id(bare).resolve(&store), Some(newest));
    assert_eq!(ResumeTarget::Id("../escape".into()).resolve(&store), None);
    assert_eq!(ResumeTarget::Id("run-missing".into()).resolve(&store), None);
}
