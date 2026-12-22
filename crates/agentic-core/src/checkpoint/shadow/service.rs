use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

use super::index::{CheckpointEntry, CheckpointIndex, TrackedFile};
use super::port::GitPort;
use crate::replay::UndoReport;
use crate::settings::create_private_dir;

const REPO_DIR: &str = "repo.git";
const MESSAGE_PREFIX: &str = "before step";
const OUTSIDE_WORK_TREE: &str = "path is outside the work tree";
const INVALID_RUN_ID: &str = "invalid run id";

pub struct ShadowCheckpoints {
    root: PathBuf,
    work_tree: PathBuf,
    git: Box<dyn GitPort>,
}

impl ShadowCheckpoints {
    pub fn new(root: PathBuf, work_tree: PathBuf, git: Box<dyn GitPort>) -> Self {
        Self {
            root,
            work_tree,
            git,
        }
    }

    pub fn has_checkpoints(&self, run_id: &str) -> bool {
        self.run_dir(run_id)
            .is_ok_and(|dir| !CheckpointIndex::load(&dir).entries.is_empty())
    }

    pub fn commit_for_step(&self, run_id: &str, step: u32) -> Option<String> {
        let dir = self.run_dir(run_id).ok()?;
        CheckpointIndex::load(&dir)
            .commit_for_step(step)
            .map(str::to_string)
    }

    pub fn checkpoint_before_step(
        &self,
        run_id: &str,
        step: u32,
        paths: &[PathBuf],
    ) -> io::Result<String> {
        let run_dir = self.run_dir(run_id)?;
        let git_dir = run_dir.join(REPO_DIR);
        let files = self.track(paths)?;
        create_private_dir(&run_dir)?;
        if !git_dir.exists() {
            self.git.init(&git_dir, &self.work_tree)?;
        }
        let existing: Vec<PathBuf> = files
            .iter()
            .filter(|file| file.existed)
            .map(|file| file.path.clone())
            .collect();
        let message = format!("{MESSAGE_PREFIX} {step}");
        let commit = self
            .git
            .commit_paths(&git_dir, &self.work_tree, &existing, &message)?;
        let mut index = CheckpointIndex::load(&run_dir);
        index.entries.retain(|entry| entry.step != step);
        index.entries.push(CheckpointEntry {
            step,
            commit: commit.clone(),
            files,
        });
        index.save(&run_dir)?;
        Ok(commit)
    }

    pub fn checkpointed_steps(&self, run_id: &str) -> Vec<CheckpointEntry> {
        let Ok(dir) = self.run_dir(run_id) else {
            return Vec::new();
        };
        let mut entries = CheckpointIndex::load(&dir).entries;
        entries.sort_by_key(|entry| entry.step);
        entries
    }

    pub fn next_checkpoint_step(&self, run_id: &str) -> u32 {
        self.checkpointed_steps(run_id)
            .last()
            .map_or(1, |entry| entry.step + 1)
    }

    pub fn rollback_to_step(&self, run_id: &str, step: u32) -> io::Result<UndoReport> {
        let run_dir = self.run_dir(run_id)?;
        let git_dir = run_dir.join(REPO_DIR);
        let mut index = CheckpointIndex::try_load(&run_dir)?;
        let mut report = UndoReport::default();
        for (entry, file) in index.earliest_per_path(step) {
            let absolute = self.work_tree.join(&file.path);
            let label = absolute.to_string_lossy().to_string();
            let outcome = if file.existed {
                let paths = [file.path.clone()];
                self.git
                    .restore_paths(&git_dir, &self.work_tree, &entry.commit, &paths)
                    .map(|()| &mut report.restored)
            } else if fs::symlink_metadata(&absolute).is_ok() {
                self.remove_created(&absolute).map(|()| &mut report.removed)
            } else {
                continue;
            };
            match outcome {
                Ok(bucket) => bucket.push(label),
                Err(_) => report.failed.push(label),
            }
        }
        if report.failed.is_empty() {
            index.truncate_from(step);
            index.save(&run_dir)?;
        }
        Ok(report)
    }

    fn remove_created(&self, absolute: &Path) -> io::Result<()> {
        fs::remove_file(absolute)?;
        let mut parent = absolute.parent();
        while let Some(dir) = parent.filter(|dir| *dir != self.work_tree) {
            if fs::remove_dir(dir).is_err() {
                break;
            }
            parent = dir.parent();
        }
        Ok(())
    }

    fn track(&self, paths: &[PathBuf]) -> io::Result<Vec<TrackedFile>> {
        paths
            .iter()
            .map(|path| {
                let path = self.relative(path)?;
                let existed = fs::symlink_metadata(self.work_tree.join(&path))
                    .is_ok_and(|metadata| !metadata.is_dir());
                Ok(TrackedFile { path, existed })
            })
            .collect()
    }

    fn relative(&self, path: &Path) -> io::Result<PathBuf> {
        let relative = path.strip_prefix(&self.work_tree).unwrap_or(path);
        let escapes = relative.is_absolute()
            || relative
                .components()
                .any(|component| matches!(component, Component::ParentDir));
        if escapes {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                OUTSIDE_WORK_TREE,
            ));
        }
        Ok(relative.to_path_buf())
    }

    fn run_dir(&self, run_id: &str) -> io::Result<PathBuf> {
        let mut components = Path::new(run_id).components();
        let valid =
            matches!(components.next(), Some(Component::Normal(_))) && components.next().is_none();
        if !valid {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, INVALID_RUN_ID));
        }
        Ok(self.root.join(run_id))
    }
}
