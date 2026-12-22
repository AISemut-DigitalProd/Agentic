#![allow(dead_code)]

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use agentic_core::checkpoint::{GitPort, ShadowCheckpoints};
use agentic_core::replay::{ReplayStore, StepInput, Thumbnailer};
use serde_json::json;
use tempfile::tempdir;

pub const RUN: &str = "run-1";

pub struct NoThumbnails;

impl Thumbnailer for NoThumbnails {
    fn jpeg_thumbnail(&self, _png: &[u8], _max_width: u32) -> Option<Vec<u8>> {
        None
    }
}

#[derive(Default)]
pub struct FakeGit {
    commits: Mutex<HashMap<String, HashMap<PathBuf, Vec<u8>>>>,
}

impl GitPort for FakeGit {
    fn init(&self, git_dir: &Path, _work_tree: &Path) -> io::Result<()> {
        fs::create_dir_all(git_dir)
    }

    fn commit_paths(
        &self,
        _git_dir: &Path,
        work_tree: &Path,
        relative_paths: &[PathBuf],
        _message: &str,
    ) -> io::Result<String> {
        let mut files = HashMap::new();
        for path in relative_paths {
            files.insert(path.clone(), fs::read(work_tree.join(path))?);
        }
        let mut commits = self.commits.lock().unwrap();
        let id = format!("commit-{}", commits.len() + 1);
        commits.insert(id.clone(), files);
        Ok(id)
    }

    fn restore_paths(
        &self,
        _git_dir: &Path,
        work_tree: &Path,
        commit: &str,
        relative_paths: &[PathBuf],
    ) -> io::Result<()> {
        let commits = self.commits.lock().unwrap();
        let files = commits
            .get(commit)
            .ok_or_else(|| io::Error::other("no commit"))?;
        for path in relative_paths {
            let content = files.get(path).ok_or_else(|| io::Error::other("no path"))?;
            let target = work_tree.join(path);
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(target, content)?;
        }
        Ok(())
    }
}

pub fn record_step(store: &ReplayStore, action: &str) {
    let input = StepInput {
        action: json!({ "action": action }),
        ..StepInput::default()
    };
    store.record(RUN, input, &NoThumbnails).unwrap();
}

pub struct Fixture {
    _dir: tempfile::TempDir,
    pub work: PathBuf,
    pub shadow_root: PathBuf,
    pub replay: ReplayStore,
    pub shadow: ShadowCheckpoints,
}

pub fn fixture(git: Box<dyn GitPort>) -> Fixture {
    let dir = tempdir().unwrap();
    let work = dir.path().join("project");
    fs::create_dir_all(&work).unwrap();
    let replay = ReplayStore::at(dir.path().join("replay"));
    let shadow_root = dir.path().join("shadow");
    let shadow = ShadowCheckpoints::new(shadow_root.clone(), work.clone(), git);
    Fixture {
        _dir: dir,
        work,
        shadow_root,
        replay,
        shadow,
    }
}
