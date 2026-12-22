use agentic_core::approval::AccountSites;
use agentic_core::checkpoint::{
    RunCheckpoint, RunStore, TrajectoryOptions, export_session, export_trajectories,
};
use agentic_core::replay::{MAX_THUMBNAIL_WIDTH, ReplayStore, StepInput, Thumbnailer};
use serde_json::{Value, json};
use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use tempfile::tempdir;

const FAKE_JPEG: &[u8] = b"jpeg-bytes";
const SAMPLE_PNG: [u8; 3] = [1, 2, 3];
const PLAIN_URL: &str = "https://shop.test/cart?id=9";
const BANK_URL: &str = "https://mybank.test/home";
const LOGGED_IN_SITE: &str = "mail.example.com";
const LOGGED_IN_URL: &str = "https://mail.example.com/inbox";
const OBSERVATION: &str = "contact jane.doe@example.com";

struct FakeThumbnailer;

impl Thumbnailer for FakeThumbnailer {
    fn jpeg_thumbnail(&self, _image: &[u8], max_width: u32) -> Option<Vec<u8>> {
        assert_eq!(max_width, MAX_THUMBNAIL_WIDTH);
        Some(FAKE_JPEG.to_vec())
    }
}

fn save_run(store: &RunStore, messages: Vec<Value>) -> String {
    let path = store.new_run_file();
    let checkpoint = RunCheckpoint {
        task: "task".to_string(),
        step: 1,
        messages,
        pending: None,
        done: true,
        at: 1,
    };
    store.save(&path, &checkpoint).unwrap();
    path.file_stem().unwrap().to_string_lossy().into_owned()
}

fn record_step(replay: &ReplayStore, run_id: &str, url: &str) {
    let input = StepInput {
        at: 1,
        action: json!({"action": "click"}),
        observation: OBSERVATION.to_string(),
        url: url.to_string(),
        screenshot_png: Some(SAMPLE_PNG.to_vec()),
        files: Vec::new(),
    };
    replay.record(run_id, input, &FakeThumbnailer).unwrap();
}

fn read_lines(path: &Path) -> Vec<Value> {
    fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

fn screenshot_options(sites: AccountSites) -> TrajectoryOptions {
    TrajectoryOptions {
        include_screenshots: true,
        account_sites: sites,
        ..TrajectoryOptions::default()
    }
}

fn exported_record(url: &str, options: TrajectoryOptions) -> (Value, std::path::PathBuf) {
    let dir = tempdir().unwrap().keep();
    let store = RunStore::at(dir.join("runs"));
    let id = save_run(&store, vec![json!({"role": "user", "content": "hi"})]);
    let replay = ReplayStore::at(dir.join("replay"));
    record_step(&replay, &id, url);
    let output = dir.join("out/train.jsonl");
    export_trajectories(&store, Some(&replay), &output, options).unwrap();
    (read_lines(&output).remove(0), dir)
}

#[test]
fn plain_site_screenshot_is_kept() {
    let (record, _dir) = exported_record(PLAIN_URL, screenshot_options(AccountSites::default()));
    assert_eq!(record["images"].as_array().unwrap().len(), 1);
}

#[test]
fn sensitive_site_screenshot_is_dropped() {
    let (record, _dir) = exported_record(BANK_URL, screenshot_options(AccountSites::default()));
    assert!(record["images"].as_array().unwrap().is_empty());
    assert_eq!(record["replay"][0]["withheld"], true);
    assert_eq!(record["replay"][0]["observation"], "");
}

#[test]
fn logged_in_site_screenshot_is_dropped() {
    let dir = tempdir().unwrap();
    let sites = AccountSites::at(dir.path().join("accounts.json"));
    sites.add(LOGGED_IN_SITE).unwrap();
    let (record, _dir) = exported_record(LOGGED_IN_URL, screenshot_options(sites));
    assert!(record["images"].as_array().unwrap().is_empty());
}

#[test]
fn replay_observations_and_urls_are_scrubbed() {
    let (record, _dir) = exported_record(PLAIN_URL, TrajectoryOptions::default());
    let entry = &record["replay"][0];
    assert_eq!(entry["action"], "click");
    assert_eq!(entry["url"], "https://shop.test/cart");
    assert_eq!(entry["observation"], "contact <email>");
    assert_eq!(entry["withheld"], false);
}

#[test]
fn message_images_are_included_only_when_enabled() {
    let messages = vec![json!({"role": "user", "content": [
        {"type": "text", "text": "look"},
        {"type": "image_url", "image_url": {"url": "data:image/png;base64,AAAA"}}
    ]})];
    for (enabled, expected) in [(false, 0), (true, 1)] {
        let dir = tempdir().unwrap();
        let store = RunStore::at(dir.path().join("runs"));
        save_run(&store, messages.clone());
        let output = dir.path().join("train.jsonl");
        let options = TrajectoryOptions {
            include_message_images: enabled,
            ..TrajectoryOptions::default()
        };
        export_trajectories(&store, None, &output, options).unwrap();
        let turn = &read_lines(&output)[0]["conversations"][0];
        assert!(turn["value"].as_str().unwrap().contains("<image>"));
        let images = turn
            .get("images")
            .map_or(0, |list| list.as_array().unwrap().len());
        assert_eq!(images, expected);
    }
}

#[test]
fn existing_output_is_refused_without_overwrite() {
    let dir = tempdir().unwrap();
    let store = RunStore::at(dir.path().join("runs"));
    save_run(&store, vec![json!({"role": "user", "content": "hi"})]);
    let output = dir.path().join("train.jsonl");
    fs::write(&output, "keep me").unwrap();
    let error =
        export_trajectories(&store, None, &output, TrajectoryOptions::default()).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::AlreadyExists);
    assert_eq!(fs::read_to_string(&output).unwrap(), "keep me");
    let forced = TrajectoryOptions {
        overwrite: true,
        ..TrajectoryOptions::default()
    };
    export_trajectories(&store, None, &output, forced).unwrap();
    assert_ne!(fs::read_to_string(&output).unwrap(), "keep me");
}

#[test]
fn single_session_export_selects_one_run() {
    let dir = tempdir().unwrap();
    let store = RunStore::at(dir.path().join("runs"));
    let message = vec![json!({"role": "user", "content": "hi"})];
    save_run(&store, message.clone());
    let wanted = save_run(&store, message);
    let output = dir.path().join("one.jsonl");
    let report =
        export_session(&store, &wanted, None, &output, TrajectoryOptions::default()).unwrap();
    assert_eq!(report.exported, 1);
    assert_eq!(read_lines(&output)[0]["id"], wanted.as_str());
    let missing = dir.path().join("none.jsonl");
    let error = export_session(
        &store,
        "run-0",
        None,
        &missing,
        TrajectoryOptions::default(),
    )
    .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::NotFound);
}
