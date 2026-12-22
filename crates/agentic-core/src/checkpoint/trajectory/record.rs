use std::io;
use std::path::Path;

use serde_json::{Value, json};

use super::convert::conversation_with_images;
use super::images::export_screenshots;
use super::options::TrajectoryOptions;
use super::privacy::replay_entries;
use crate::checkpoint::RunStore;
use crate::replay::ReplayStore;
use crate::skills::scrub_for_export;

pub(super) fn run_id(run_file: &Path) -> io::Result<String> {
    run_file
        .file_stem()
        .and_then(|stem| stem.to_str())
        .map(str::to_string)
        .ok_or_else(|| io::ErrorKind::InvalidInput.into())
}

pub fn export_run_record(
    run_file: &Path,
    replay: Option<&ReplayStore>,
    output_dir: &Path,
    options: &TrajectoryOptions,
) -> io::Result<Value> {
    let checkpoint = RunStore::load(run_file).ok_or(io::ErrorKind::InvalidData)?;
    let id = run_id(run_file)?;
    let steps = replay.map(|store| store.steps(&id)).unwrap_or_default();
    let mut record = json!({
        "id": id,
        "conversations": conversation_with_images(
            &checkpoint.messages,
            options.include_message_images,
        ),
        "task": scrub_for_export(&checkpoint.task),
        "step": checkpoint.step,
        "done": checkpoint.done,
        "at": checkpoint.at,
        "replay_steps": steps.len(),
        "replay": replay_entries(&steps, options),
    });
    if let (true, Some(store)) = (options.include_screenshots, replay) {
        record["images"] = json!(export_screenshots(store, &id, output_dir, options)?);
    }
    Ok(record)
}
