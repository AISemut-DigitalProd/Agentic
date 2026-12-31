use std::fs;
use std::path::{Path, PathBuf};

use agentic_core::settings::AppPaths;

use super::task_set::Task;

const EVAL_DIR: &str = "eval-tasks";
const DIR_PLACEHOLDER: &str = "{dir}";

pub struct TaskWorkspace {
    dir: PathBuf,
    relative: String,
}

impl TaskWorkspace {
    pub fn prepare(task: &Task) -> Result<Self, String> {
        Self::prepare_under(&AppPaths::from_env().workspace_dir(), task)
    }

    pub fn prepare_under(root: &Path, task: &Task) -> Result<Self, String> {
        let relative = format!("{EVAL_DIR}/{}", task.id);
        let dir = root.join(&relative);
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
        for file in &task.setup {
            let path = dir.join(&file.path);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(|error| error.to_string())?;
            }
            fs::write(&path, &file.content).map_err(|error| error.to_string())?;
        }
        Ok(Self { dir, relative })
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn prompt_for(&self, task: &Task) -> String {
        task.prompt.replace(DIR_PLACEHOLDER, &self.relative)
    }

    pub fn cleanup(self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}
