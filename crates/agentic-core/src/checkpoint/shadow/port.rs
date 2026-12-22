use std::io;
use std::path::{Path, PathBuf};

pub trait GitPort: Send + Sync {
    fn init(&self, git_dir: &Path, work_tree: &Path) -> io::Result<()>;

    fn commit_paths(
        &self,
        git_dir: &Path,
        work_tree: &Path,
        relative_paths: &[PathBuf],
        message: &str,
    ) -> io::Result<String>;

    fn restore_paths(
        &self,
        git_dir: &Path,
        work_tree: &Path,
        commit: &str,
        relative_paths: &[PathBuf],
    ) -> io::Result<()>;
}
