use agentic_core::memory::{REPLAY_UNLIMITED_BYTES, purge_replay};
use agentic_core::replay::{
    FileSnapshot, MAX_THUMBNAIL_WIDTH, ReplayStore, StepInput, Thumbnailer, classify_irreversible,
    resume_from_step, undo_files_from,
};
use serde_json::json;
use std::cell::Cell;
use std::fs;
use tempfile::tempdir;

const RUN: &str = "run-1";
const DAY: u64 = 86_400;
const START: u64 = 1_000 * DAY;
const FAKE_JPEG: &[u8] = b"jpeg-bytes";
const SAMPLE_PNG: [u8; 3] = [1, 2, 3];
const RETENTION_DAYS: u32 = 7;

struct FakeThumbnailer {
    seen_width: Cell<u32>,
}

impl Thumbnailer for FakeThumbnailer {
    fn jpeg_thumbnail(&self, _image: &[u8], max_width: u32) -> Option<Vec<u8>> {
        self.seen_width.set(max_width);
        Some(FAKE_JPEG.to_vec())
    }
}

fn thumbnailer() -> FakeThumbnailer {
    FakeThumbnailer {
        seen_width: Cell::new(0),
    }
}

fn step(action: serde_json::Value, url: &str, at: u64) -> StepInput {
    StepInput {
        at,
        action,
        observation: format!("saw {url}"),
        url: url.to_string(),
        screenshot_png: Some(SAMPLE_PNG.to_vec()),
        files: Vec::new(),
    }
}

fn snapshot(path: &std::path::Path, before: Option<&str>) -> FileSnapshot {
    FileSnapshot {
        path: path.display().to_string(),
        before: before.map(str::to_string),
    }
}

#[test]
fn timeline_lists_steps_and_get_returns_one() {
    let dir = tempdir().unwrap();
    let store = ReplayStore::at(dir.path().to_path_buf());
    let fake = thumbnailer();
    let first = step(json!({"action": "open"}), "https://a.test", START);
    let second = step(json!({"action": "click"}), "https://b.test", START + 1);
    store.record(RUN, first, &fake).unwrap();
    store.record(RUN, second, &fake).unwrap();
    assert_eq!(fake.seen_width.get(), MAX_THUMBNAIL_WIDTH);
    let timeline = store.timeline(RUN);
    assert_eq!(timeline.len(), 2);
    assert_eq!(timeline[1].action_name, "click");
    assert!(timeline[0].has_screenshot);
    let loaded = store.step(RUN, 2).unwrap();
    assert_eq!(loaded.url, "https://b.test");
    assert!(loaded.screenshot_jpeg_base64.is_some());
    assert!(store.step(RUN, 9).is_none());
    assert!(
        store
            .record("../evil", StepInput::default(), &fake)
            .is_err()
    );
}

#[test]
fn undo_restores_files_and_lists_irreversible_actions() {
    let dir = tempdir().unwrap();
    let store = ReplayStore::at(dir.path().join("replay"));
    let fake = thumbnailer();
    let kept = dir.path().join("kept.txt");
    let created = dir.path().join("created.txt");
    fs::write(&kept, "after").unwrap();
    fs::write(&created, "new").unwrap();
    let mut edit = step(json!({"action": "write_file"}), "", START);
    edit.files = vec![snapshot(&kept, Some("original"))];
    let mut create = step(json!({"action": "write_file"}), "", START + 1);
    create.files = vec![snapshot(&created, None)];
    let send = step(
        json!({"action": "click", "label": "Send"}),
        "https://mail.test",
        START + 2,
    );
    for input in [edit, create, send] {
        store.record(RUN, input, &fake).unwrap();
    }
    let report = undo_files_from(&store, RUN, 2);
    assert_eq!(report.removed.len(), 1);
    assert!(report.restored.is_empty());
    assert!(!created.exists());
    assert_eq!(fs::read_to_string(&kept).unwrap(), "after");
    assert_eq!(report.cannot_undo.len(), 1);
    assert_eq!(report.cannot_undo[0].step, 3);
    let full = undo_files_from(&store, RUN, 1);
    assert_eq!(fs::read_to_string(&kept).unwrap(), "original");
    assert_eq!(full.restored.len(), 1);
}

#[test]
fn resume_builds_checkpoint_from_chosen_step() {
    let dir = tempdir().unwrap();
    let store = ReplayStore::at(dir.path().to_path_buf());
    let fake = thumbnailer();
    let inputs = [
        step(json!({"action": "open"}), "https://a.test", START),
        step(
            json!({"action": "submit_form"}),
            "https://b.test",
            START + 1,
        ),
        step(json!({"action": "scroll"}), "https://c.test", START + 2),
    ];
    for input in inputs {
        store.record(RUN, input, &fake).unwrap();
    }
    let plan = resume_from_step(&store, RUN, 2, "try another form", START + 9).unwrap();
    assert_eq!(plan.url.as_deref(), Some("https://b.test"));
    assert_eq!(plan.checkpoint.task, "try another form");
    assert_eq!(plan.checkpoint.step, 2);
    let prompt = plan.checkpoint.messages[0]["content"].as_str().unwrap();
    assert!(prompt.contains("try another form") && prompt.contains("open"));
    assert!(!prompt.contains("scroll"));
    assert_eq!(plan.replayed_irreversible.len(), 1);
    assert!(resume_from_step(&store, RUN, 7, "x", START).is_none());
}

#[test]
fn cleanup_removes_expired_and_oversized_runs() {
    let dir = tempdir().unwrap();
    let store = ReplayStore::at(dir.path().to_path_buf());
    let fake = thumbnailer();
    let open = json!({"action": "open"});
    store
        .record("old", step(open.clone(), "u", START), &fake)
        .unwrap();
    store
        .record("mid", step(open.clone(), "u", START + 8 * DAY), &fake)
        .unwrap();
    store
        .record("new", step(open, "u", START + 9 * DAY), &fake)
        .unwrap();
    let now = START + 10 * DAY;
    let removed = purge_replay(&store, RETENTION_DAYS, REPLAY_UNLIMITED_BYTES, now).unwrap();
    assert_eq!(removed, 1);
    let usage = store.usage();
    assert_eq!(usage.len(), 2);
    let removed = purge_replay(&store, 0, usage[0].bytes, now).unwrap();
    assert_eq!(removed, 1);
    let left = store.usage();
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].run_id, "new");
}

#[test]
fn leaving_a_page_is_flagged_irreversible() {
    assert!(
        classify_irreversible(&json!({"action": "navigate", "url": "https://a.test"})).is_some()
    );
    assert!(
        classify_irreversible(&json!({"action": "open_tab", "url": "https://a.test"})).is_none()
    );
}
