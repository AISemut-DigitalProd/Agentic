use std::fs;
use std::io;
use std::path::Path;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use super::options::TrajectoryOptions;
use super::privacy::step_is_private;
use crate::replay::{ReplayStore, StepRecord};
use crate::settings::create_private_dir;

pub const IMAGES_DIR: &str = "images";
const IMAGE_EXTENSION: &str = "jpg";
const INDEX_WIDTH: usize = 5;

fn decode(step: &StepRecord) -> Option<Vec<u8>> {
    STANDARD
        .decode(step.screenshot_jpeg_base64.as_deref()?)
        .ok()
}

pub(super) fn export_screenshots(
    replay: &ReplayStore,
    run_id: &str,
    output_dir: &Path,
    options: &TrajectoryOptions,
) -> io::Result<Vec<String>> {
    let mut references = Vec::new();
    for step in replay.steps(run_id) {
        if step_is_private(&step, options) {
            continue;
        }
        let Some(bytes) = decode(&step) else {
            continue;
        };
        let relative = format!(
            "{IMAGES_DIR}/{run_id}/step-{:0INDEX_WIDTH$}.{IMAGE_EXTENSION}",
            step.index
        );
        let target = output_dir.join(&relative);
        if let Some(parent) = target.parent() {
            create_private_dir(parent)?;
        }
        fs::write(&target, bytes)?;
        references.push(relative);
    }
    Ok(references)
}
