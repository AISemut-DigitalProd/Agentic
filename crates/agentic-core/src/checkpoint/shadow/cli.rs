use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::port::GitPort;

const GIT_PROGRAM: &str = "git";
const GIT_DIR_VARIABLE: &str = "GIT_DIR";
const WORK_TREE_VARIABLE: &str = "GIT_WORK_TREE";
const COMMITTER_NAME: &str = "agentic";
const COMMITTER_EMAIL: &str = "agentic@localhost";
const NO_HOOKS_PATH: &str = "/dev/null";

#[derive(Debug, Clone, Copy, Default)]
pub struct CliGit;

impl CliGit {
    fn run(
        git_dir: &Path,
        work_tree: &Path,
        args: &[&str],
        paths: &[PathBuf],
    ) -> io::Result<String> {
        let output = Command::new(GIT_PROGRAM)
            .env(GIT_DIR_VARIABLE, git_dir)
            .env(WORK_TREE_VARIABLE, work_tree)
            .current_dir(work_tree)
            .args(["-c", "commit.gpgsign=false"])
            .args(["-c", &format!("core.hooksPath={NO_HOOKS_PATH}")])
            .args(["-c", &format!("user.name={COMMITTER_NAME}")])
            .args(["-c", &format!("user.email={COMMITTER_EMAIL}")])
            .args(args)
            .args(paths)
            .output()?;
        if !output.status.success() {
            let message = String::from_utf8_lossy(&output.stderr).trim().to_string();
            return Err(io::Error::other(message));
        }
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }
}

impl GitPort for CliGit {
    fn init(&self, git_dir: &Path, work_tree: &Path) -> io::Result<()> {
        Self::run(git_dir, work_tree, &["init", "--quiet"], &[]).map(|_| ())
    }

    fn commit_paths(
        &self,
        git_dir: &Path,
        work_tree: &Path,
        relative_paths: &[PathBuf],
        message: &str,
    ) -> io::Result<String> {
        if !relative_paths.is_empty() {
            let add = ["add", "--force", "--"];
            Self::run(git_dir, work_tree, &add, relative_paths)?;
        }
        let commit = [
            "commit",
            "--quiet",
            "--allow-empty",
            "--no-verify",
            "-m",
            message,
        ];
        Self::run(git_dir, work_tree, &commit, &[])?;
        Self::run(git_dir, work_tree, &["rev-parse", "HEAD"], &[])
    }

    fn restore_paths(
        &self,
        git_dir: &Path,
        work_tree: &Path,
        commit: &str,
        relative_paths: &[PathBuf],
    ) -> io::Result<()> {
        if relative_paths.is_empty() {
            return Ok(());
        }
        let args = ["checkout", commit, "--"];
        Self::run(git_dir, work_tree, &args, relative_paths).map(|_| ())
    }
}
