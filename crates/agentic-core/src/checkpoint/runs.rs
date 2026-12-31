use std::path::{Path, PathBuf};

use serde::Serialize;

use super::store::{RUN_PREFIX, RUN_SUFFIX, RunStore, is_run_file};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RunSummary {
    pub path: PathBuf,
    pub task: String,
    pub step: u32,
    pub at: u64,
    pub done: bool,
}

impl RunSummary {
    pub fn id(&self) -> String {
        self.path
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default()
    }
}

impl RunStore {
    pub fn runs(&self) -> Vec<RunSummary> {
        self.runs_newest_first()
            .into_iter()
            .map(|(path, run)| RunSummary {
                path,
                task: run.task,
                step: run.step,
                at: run.at,
                done: run.done,
            })
            .collect()
    }

    pub fn latest(&self) -> Option<PathBuf> {
        self.runs_newest_first()
            .into_iter()
            .next()
            .map(|(path, _)| path)
    }

    pub fn path_for_id(&self, id: &str) -> Option<PathBuf> {
        let stem = id.trim().trim_end_matches(RUN_SUFFIX);
        let stem = match stem.starts_with(RUN_PREFIX) {
            true => stem.to_string(),
            false => format!("{RUN_PREFIX}{stem}"),
        };
        let path = self.dir().join(format!("{stem}{RUN_SUFFIX}"));
        self.owns(&path).then_some(path)
    }

    pub fn owns(&self, path: &Path) -> bool {
        is_run_file(path) && path.parent() == Some(self.dir()) && path.is_file()
    }
}
