use std::path::{Path, PathBuf};

use serde::Serialize;

use super::store::{RunStore, is_run_file};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RunSummary {
    pub path: PathBuf,
    pub task: String,
    pub step: u32,
    pub at: u64,
    pub done: bool,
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

    pub fn owns(&self, path: &Path) -> bool {
        is_run_file(path) && path.parent() == Some(self.dir()) && path.is_file()
    }
}
