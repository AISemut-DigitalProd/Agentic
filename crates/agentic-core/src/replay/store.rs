use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use super::irreversible::classify_irreversible;
use super::thumbnail::{MAX_THUMBNAIL_WIDTH, Thumbnailer};
use super::types::{StepInput, StepRecord, StepSummary};
use crate::settings::{create_private_dir, write_private};

pub const MAX_OBSERVATION_CHARS: usize = 4_000;
const STEP_PREFIX: &str = "step-";
const STEP_EXTENSION: &str = "json";
const STEP_DIGITS: usize = 5;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplayStore {
    dir: PathBuf,
}

impl ReplayStore {
    pub fn at(dir: PathBuf) -> Self {
        Self { dir }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn record(
        &self,
        run_id: &str,
        input: StepInput,
        thumbnailer: &dyn Thumbnailer,
    ) -> io::Result<u32> {
        let run_dir = self.run_dir(run_id)?;
        create_private_dir(&run_dir)?;
        let index = self.steps(run_id).last().map_or(1, |step| step.index + 1);
        let record = StepRecord {
            index,
            at: input.at,
            irreversible: classify_irreversible(&input.action),
            action: input.action,
            observation: input
                .observation
                .chars()
                .take(MAX_OBSERVATION_CHARS)
                .collect(),
            url: input.url,
            screenshot_jpeg_base64: input
                .screenshot_png
                .as_deref()
                .and_then(|image| thumbnailer.jpeg_thumbnail(image, MAX_THUMBNAIL_WIDTH))
                .map(|jpeg| STANDARD.encode(jpeg)),
            files: input.files,
        };
        let text = serde_json::to_string(&record).map_err(io::Error::other)?;
        write_private(&run_dir.join(step_file_name(index)), &text)?;
        Ok(index)
    }

    pub fn timeline(&self, run_id: &str) -> Vec<StepSummary> {
        self.steps(run_id).iter().map(StepRecord::summary).collect()
    }

    pub fn step(&self, run_id: &str, index: u32) -> Option<StepRecord> {
        let path = self.run_dir(run_id).ok()?.join(step_file_name(index));
        serde_json::from_str(&fs::read_to_string(path).ok()?).ok()
    }

    pub fn steps(&self, run_id: &str) -> Vec<StepRecord> {
        let Ok(run_dir) = self.run_dir(run_id) else {
            return Vec::new();
        };
        let Ok(entries) = fs::read_dir(run_dir) else {
            return Vec::new();
        };
        let mut steps: Vec<StepRecord> = entries
            .flatten()
            .filter(|entry| is_step_file(&entry.path()))
            .filter_map(|entry| fs::read_to_string(entry.path()).ok())
            .filter_map(|text| serde_json::from_str(&text).ok())
            .collect();
        steps.sort_by_key(|step| step.index);
        steps
    }

    pub(super) fn run_dir(&self, run_id: &str) -> io::Result<PathBuf> {
        let valid = !run_id.is_empty()
            && run_id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if !valid {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        Ok(self.dir.join(run_id))
    }
}

fn step_file_name(index: u32) -> String {
    format!("{STEP_PREFIX}{index:0STEP_DIGITS$}.{STEP_EXTENSION}")
}

fn is_step_file(path: &Path) -> bool {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default();
    name.starts_with(STEP_PREFIX) && path.extension().is_some_and(|ext| ext == STEP_EXTENSION)
}
