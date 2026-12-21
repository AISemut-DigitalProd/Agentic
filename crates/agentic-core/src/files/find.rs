use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use super::roots::resolve_in_roots;
use super::workspace::FileTools;

pub const MIN_FIND_LIMIT: usize = 1;
pub const MAX_FIND_LIMIT: usize = 100;
const MAX_VISITED: usize = 50_000;
const EMPTY_QUERY: &str = "Search query is empty.";
const NO_ROOTS: &str = "No allowed folders are available.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileHit {
    pub path: PathBuf,
    pub is_dir: bool,
}

impl FileTools {
    pub fn find_files(
        &self,
        query: &str,
        path: Option<&str>,
        limit: usize,
    ) -> Result<Vec<FileHit>, String> {
        let needle = query.trim().to_lowercase();
        if needle.is_empty() {
            return Err(EMPTY_QUERY.into());
        }
        let limit = limit.clamp(MIN_FIND_LIMIT, MAX_FIND_LIMIT);
        let mut walk = Walk {
            needle,
            limit,
            hits: Vec::new(),
            seen: HashSet::new(),
            visited: 0,
        };
        let mut stack = self.start_dirs(path)?;
        while let Some(dir) = stack.pop() {
            if walk.scan(&dir, &mut stack) {
                break;
            }
        }
        Ok(walk.hits)
    }

    fn start_dirs(&self, path: Option<&str>) -> Result<Vec<PathBuf>, String> {
        match path.map(str::trim).filter(|value| !value.is_empty()) {
            Some(raw) => {
                let start = resolve_in_roots(&self.roots, raw)?;
                if !start.is_dir() {
                    return Err(format!("{} is not a folder.", start.display()));
                }
                Ok(vec![start])
            }
            None if self.roots.is_empty() => Err(NO_ROOTS.into()),
            None => Ok(self.roots.clone()),
        }
    }
}

struct Walk {
    needle: String,
    limit: usize,
    hits: Vec<FileHit>,
    seen: HashSet<PathBuf>,
    visited: usize,
}

impl Walk {
    fn scan(&mut self, dir: &Path, stack: &mut Vec<PathBuf>) -> bool {
        let Ok(entries) = fs::read_dir(dir) else {
            return false;
        };
        for entry in entries.flatten() {
            self.visited += 1;
            if self.visited > MAX_VISITED {
                return true;
            }
            let entry_path = entry.path();
            let Ok(meta) = fs::symlink_metadata(&entry_path) else {
                continue;
            };
            if meta.file_type().is_symlink() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_lowercase();
            if name.contains(&self.needle) && self.seen.insert(entry_path.clone()) {
                self.hits.push(FileHit {
                    path: entry_path.clone(),
                    is_dir: meta.is_dir(),
                });
                if self.hits.len() >= self.limit {
                    return true;
                }
            }
            if meta.is_dir() {
                stack.push(entry_path);
            }
        }
        false
    }
}

pub fn format_hits(query: &str, hits: &[FileHit]) -> String {
    if hits.is_empty() {
        return format!("No files or folders matching '{query}'.");
    }
    hits.iter()
        .map(|hit| {
            let kind = if hit.is_dir { "dir" } else { "file" };
            format!("[{kind}] {}", hit.path.display())
        })
        .collect::<Vec<_>>()
        .join("\n")
}
