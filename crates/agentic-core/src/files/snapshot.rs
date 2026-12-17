use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::time::UNIX_EPOCH;

pub type FileStamps = HashMap<String, (u64, u64)>;

const MAX_DEPTH: usize = 6;
const MAX_ENTRIES: usize = 1024;
const IGNORED: [&str; 3] = ["__pycache__", ".DS_Store", ".agentic_exec.py"];

pub fn snapshot(root: &Path) -> FileStamps {
    let mut out = HashMap::new();
    let mut budget = MAX_ENTRIES;
    walk(root, root, &mut out, 0, &mut budget);
    out
}

fn walk(root: &Path, dir: &Path, out: &mut FileStamps, depth: usize, budget: &mut usize) {
    if depth > MAX_DEPTH {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if *budget == 0 {
            break;
        }
        *budget -= 1;
        let path = entry.path();
        let Some(relative) = relative_path(root, &path) else {
            continue;
        };
        if is_ignored(&relative) {
            continue;
        }
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.is_dir() {
            walk(root, &path, out, depth + 1, budget);
        } else if meta.is_file() {
            let modified = meta
                .modified()
                .ok()
                .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                .map(|elapsed| elapsed.as_nanos() as u64)
                .unwrap_or(0);
            out.insert(relative, (modified, meta.len()));
        }
    }
}

fn relative_path(root: &Path, path: &Path) -> Option<String> {
    path.strip_prefix(root)
        .ok()
        .map(|relative| relative.to_string_lossy().replace('\\', "/"))
}

fn is_ignored(relative: &str) -> bool {
    relative.split('/').any(|part| IGNORED.contains(&part))
}
