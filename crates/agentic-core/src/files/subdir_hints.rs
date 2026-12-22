use std::collections::HashSet;
use std::path::{Path, PathBuf};

use super::hint_file::load_hint;
use super::jail::resolve_under;

const HINT_SEPARATOR: &str = "\n\n";

#[derive(Debug, Default)]
pub struct SubdirHints {
    seen: HashSet<PathBuf>,
}

impl SubdirHints {
    pub fn hints_for(&mut self, workspace: &Path, raw_path: &str) -> Option<String> {
        let root = resolve_under(workspace, "").ok()?;
        let target = resolve_under(&root, raw_path).ok()?;
        let hints: Vec<String> = self
            .unseen_directories(&root, &target)
            .iter()
            .rev()
            .filter_map(|directory| load_hint(&root, directory))
            .collect();
        if hints.is_empty() {
            return None;
        }
        Some(format!("{HINT_SEPARATOR}{}", hints.join(HINT_SEPARATOR)))
    }

    fn unseen_directories(&mut self, root: &Path, target: &Path) -> Vec<PathBuf> {
        let mut directories = Vec::new();
        let mut current = directory_of(target);
        while current.starts_with(root) && self.seen.insert(current.clone()) {
            directories.push(current.clone());
            match current.parent() {
                Some(parent) => current = parent.to_path_buf(),
                None => break,
            }
        }
        directories
    }
}

pub fn append_hints(observation: String, hints: Option<String>) -> String {
    match hints {
        Some(hints) => observation + &hints,
        None => observation,
    }
}

fn directory_of(target: &Path) -> PathBuf {
    if target.is_dir() {
        return target.to_path_buf();
    }
    target
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| target.to_path_buf())
}
