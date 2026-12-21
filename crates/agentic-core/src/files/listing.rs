use std::fs;
use std::path::Path;

use super::workspace::FileTools;

const MAX_SEARCH_HITS: usize = 40;
const EMPTY_QUERY: &str = "Search query is empty.";

impl FileTools {
    pub fn list_dir(&self, path: &str) -> Result<String, String> {
        let target = self.resolve_workspace(path)?;
        let entries = fs::read_dir(&target)
            .map_err(|error| format!("Failed to read folder {path}: {error}"))?;
        let mut items: Vec<String> = entries
            .flatten()
            .map(|entry| {
                let name = entry.file_name().to_string_lossy().into_owned();
                let metadata = entry.metadata();
                let is_dir = metadata.as_ref().is_ok_and(|meta| meta.is_dir());
                let kind = if is_dir { "dir" } else { "file" };
                let size = metadata.map(|meta| meta.len()).unwrap_or(0);
                format!("[{kind}] {name} ({size} B)")
            })
            .collect();
        items.sort();
        if items.is_empty() {
            Ok(format!("Folder {} is empty.", target.display()))
        } else {
            Ok(items.join("\n"))
        }
    }

    pub fn search_files(&self, query: &str, path: &str) -> Result<String, String> {
        let needle = query.trim().to_lowercase();
        if needle.is_empty() {
            return Err(EMPTY_QUERY.into());
        }
        let root = self.resolve_workspace(path)?;
        let mut hits = Vec::new();
        let mut stack = vec![root.clone()];
        while let Some(dir) = stack.pop() {
            let Ok(entries) = fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let file = entry.path();
                if file.is_dir() {
                    stack.push(file);
                    continue;
                }
                collect_line_hits(&root, &file, &needle, &mut hits);
                if hits.len() >= MAX_SEARCH_HITS {
                    hits.truncate(MAX_SEARCH_HITS);
                    return Ok(hits.join("\n"));
                }
            }
        }
        if hits.is_empty() {
            Ok(format!("No matches for '{query}' in the workspace."))
        } else {
            Ok(hits.join("\n"))
        }
    }
}

fn collect_line_hits(root: &Path, file: &Path, needle: &str, hits: &mut Vec<String>) {
    let Ok(text) = fs::read_to_string(file) else {
        return;
    };
    let relative = file.strip_prefix(root).unwrap_or(file).display();
    for (index, line) in text.lines().enumerate() {
        if line.to_lowercase().contains(needle) {
            hits.push(format!("{}:{}: {}", relative, index + 1, line.trim()));
            if hits.len() >= MAX_SEARCH_HITS {
                return;
            }
        }
    }
}
