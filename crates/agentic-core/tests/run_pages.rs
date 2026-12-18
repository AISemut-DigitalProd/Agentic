#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/scripted.rs"]
mod scripted;

use std::path::{Path, PathBuf};
use std::time::Instant;

use agentic_core::agent::{NOTHING_TO_RESUME_LOG, RESUMING_LOG};
use agentic_core::checkpoint::{RunCheckpoint, RunStore};
use scripted::scripted;
use tempfile::tempdir;

fn save(store: &RunStore, task: &str, at: u64, done: bool) -> PathBuf {
    let path = store.new_run_file();
    let checkpoint = RunCheckpoint {
        task: task.into(),
        step: 2,
        done,
        at,
        ..RunCheckpoint::default()
    };
    store.save(&path, &checkpoint).unwrap();
    path
}

fn store_in(root: &Path) -> RunStore {
    RunStore::at(root.join("runs"))
}

#[test]
fn runs_are_listed_newest_first_with_their_status() {
    let dir = tempdir().unwrap();
    let store = store_in(dir.path());
    save(&store, "older", 10, true);
    save(&store, "newer", 20, false);
    let runs = store.runs();
    let tasks: Vec<(&str, bool)> = runs
        .iter()
        .map(|run| (run.task.as_str(), run.done))
        .collect();
    assert_eq!(tasks, [("newer", false), ("older", true)]);
    assert!(
        runs.iter()
            .all(|run| run.step == 2 && store.owns(&run.path))
    );
}

#[test]
fn a_chosen_run_file_resumes_even_when_it_is_not_the_latest() {
    let dir = tempdir().unwrap();
    let store = store_in(dir.path());
    let chosen = save(&store, "chosen task", 10, true);
    save(&store, "latest task", 20, false);
    let (rt, ui) = scripted(vec![]);
    let mut rt = rt.with_run_store(store);
    assert!(rt.resume_run_file(&chosen, Instant::now()));
    assert!(rt.state.running);
    assert_eq!(rt.state.task, "chosen task");
    assert_eq!(rt.state.run_file.as_deref(), Some(chosen.as_path()));
    assert!(ui.lines().iter().any(|line| line == RESUMING_LOG));
}

#[test]
fn files_outside_the_run_folder_are_refused() {
    let dir = tempdir().unwrap();
    let store = store_in(dir.path());
    let outside = RunStore::at(dir.path().join("elsewhere"));
    let foreign = save(&outside, "foreign", 10, false);
    let (rt, ui) = scripted(vec![]);
    let mut rt = rt.with_run_store(store);
    assert!(!rt.resume_run_file(&foreign, Instant::now()));
    assert!(!rt.state.running);
    assert_eq!(ui.lines(), [NOTHING_TO_RESUME_LOG]);
}
