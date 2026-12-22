use agentic_core::checkpoint::{
    IMAGES_DIR, RunCheckpoint, RunStore, TrajectoryOptions, export_trajectories,
};
use agentic_core::replay::{MAX_THUMBNAIL_WIDTH, ReplayStore, StepInput, Thumbnailer};
use serde_json::{Value, json};
use std::fs;
use std::path::Path;
use tempfile::tempdir;

const FAKE_JPEG: &[u8] = b"jpeg-bytes";
const SAMPLE_PNG: [u8; 3] = [1, 2, 3];

struct FakeThumbnailer;

impl Thumbnailer for FakeThumbnailer {
    fn jpeg_thumbnail(&self, _image: &[u8], max_width: u32) -> Option<Vec<u8>> {
        assert_eq!(max_width, MAX_THUMBNAIL_WIDTH);
        Some(FAKE_JPEG.to_vec())
    }
}

fn save_run(store: &RunStore, task: &str, at: u64) -> String {
    let path = store.new_run_file();
    let checkpoint = RunCheckpoint {
        task: task.to_string(),
        step: 1,
        messages: vec![json!({"role": "user", "content": task})],
        pending: None,
        done: true,
        at,
    };
    store.save(&path, &checkpoint).unwrap();
    path.file_stem().unwrap().to_string_lossy().into_owned()
}

fn read_lines(path: &Path) -> Vec<Value> {
    fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

fn replay_with_screenshot(dir: &Path, run_id: &str) -> ReplayStore {
    let replay = ReplayStore::at(dir.join("replay"));
    let input = StepInput {
        at: 1,
        action: json!({"action": "click"}),
        observation: "ok".to_string(),
        url: "https://shop.test".to_string(),
        screenshot_png: Some(SAMPLE_PNG.to_vec()),
        files: Vec::new(),
    };
    replay.record(run_id, input, &FakeThumbnailer).unwrap();
    replay
}

#[test]
fn batch_writes_one_line_per_run_and_skips_unreadable() {
    let dir = tempdir().unwrap();
    let store = RunStore::at(dir.path().join("runs"));
    save_run(&store, "first", 1);
    save_run(&store, "second", 2);
    fs::write(store.dir().join("run-broken.json"), "{not json").unwrap();
    let output = dir.path().join("out/train.jsonl");
    let report = export_trajectories(&store, None, &output, TrajectoryOptions::default()).unwrap();
    assert_eq!(report.exported, 2);
    assert_eq!(report.skipped, 1);
    let lines = read_lines(&output);
    assert_eq!(lines.len(), 2);
    assert!(lines.iter().all(|line| line["conversations"].is_array()));
}

#[test]
fn empty_store_writes_an_empty_file() {
    let dir = tempdir().unwrap();
    let store = RunStore::at(dir.path().join("none"));
    let output = dir.path().join("empty.jsonl");
    let report = export_trajectories(&store, None, &output, TrajectoryOptions::default()).unwrap();
    assert_eq!((report.exported, report.skipped), (0, 0));
    assert_eq!(fs::read_to_string(&output).unwrap(), "");
}

#[test]
fn screenshots_are_off_by_default() {
    let dir = tempdir().unwrap();
    let store = RunStore::at(dir.path().join("runs"));
    let id = save_run(&store, "task", 1);
    let replay = replay_with_screenshot(dir.path(), &id);
    let output = dir.path().join("out/train.jsonl");
    export_trajectories(&store, Some(&replay), &output, TrajectoryOptions::default()).unwrap();
    let record = &read_lines(&output)[0];
    assert_eq!(record["replay_steps"], 1);
    assert!(record.get("images").is_none());
    assert!(!dir.path().join("out").join(IMAGES_DIR).exists());
}

#[test]
fn enabled_screenshots_are_copied_and_referenced_relatively() {
    let dir = tempdir().unwrap();
    let store = RunStore::at(dir.path().join("runs"));
    let id = save_run(&store, "task", 1);
    let replay = replay_with_screenshot(dir.path(), &id);
    let output = dir.path().join("out/train.jsonl");
    let options = TrajectoryOptions {
        include_screenshots: true,
        ..TrajectoryOptions::default()
    };
    export_trajectories(&store, Some(&replay), &output, options).unwrap();
    let record = &read_lines(&output)[0];
    let reference = record["images"][0].as_str().unwrap();
    assert_eq!(reference, format!("{IMAGES_DIR}/{id}/step-00001.jpg"));
    let copied = fs::read(dir.path().join("out").join(reference)).unwrap();
    assert_eq!(copied, FAKE_JPEG);
}
