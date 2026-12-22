use std::io;
use std::path::Path;

use serde_json::{Value, json};

use super::convert::conversation_from_messages;
use super::images::export_screenshots;
use crate::checkpoint::RunStore;
use crate::replay::ReplayStore;
use crate::skills::scrub_for_export;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TrajectoryOptions {
    pub include_screenshots: bool,
}

fn run_id(run_file: &Path) -> io::Result<String> {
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
    options: TrajectoryOptions,
) -> io::Result<Value> {
    let checkpoint = RunStore::load(run_file).ok_or(io::ErrorKind::InvalidData)?;
    let id = run_id(run_file)?;
    let replay_steps = replay.map_or(0, |store| store.steps(&id).len());
    let mut record = json!({
        "id": id,
        "conversations": conversation_from_messages(&checkpoint.messages),
        "task": scrub_for_export(&checkpoint.task),
        "step": checkpoint.step,
        "done": checkpoint.done,
        "at": checkpoint.at,
        "replay_steps": replay_steps,
    });
    if let (true, Some(store)) = (options.include_screenshots, replay) {
        record["images"] = json!(export_screenshots(store, &id, output_dir)?);
    }
    Ok(record)
}
