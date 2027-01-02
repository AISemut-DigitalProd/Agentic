use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::Serialize;

const MAX_FILE_BYTES: u64 = 512 * 1024;
const MAX_DEPTH: usize = 6;
const SKIP_DIRS: &[&str] = &[
    ".git",
    ".npm",
    ".cache",
    ".vite",
    ".turbo",
    "coverage",
    "target",
    "node_modules",
    ".next",
    "dist",
    "build",
    "__pycache__",
    ".venv",
    ".idea",
    ".DS_Store",
];

#[derive(Debug, Clone, Serialize)]
pub struct TreeNode {
    pub path: String,
    pub name: String,
    pub is_dir: bool,
    pub depth: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct IdeFileContent {
    pub path: String,
    pub content: String,
    pub language: String,
    pub lines: usize,
    pub bytes: usize,
}

pub fn safe_resolve(workspace: &Path, rel_path: &str) -> Result<PathBuf, String> {
    let trimmed = rel_path.trim().trim_start_matches('/');
    if trimmed.is_empty() {
        return Err("File path is required.".into());
    }
    let rel = Path::new(trimmed);
    for comp in rel.components() {
        match comp {
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err("Path escapes workspace root.".into());
            }
            _ => {}
        }
    }
    let joined = workspace.join(rel);
    let base = workspace.canonicalize().map_err(|e| e.to_string())?;
    // New files may have missing parents. Check the nearest existing ancestor.
    for ancestor in joined.ancestors() {
        match ancestor.symlink_metadata() {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e.to_string()),
            Ok(_) => {
                if !ancestor.canonicalize().map_err(|e| e.to_string())?.starts_with(&base) {
                    return Err("Symlink escapes workspace root.".into());
                }
                break;
            }
        }
    }
    Ok(joined)
}

fn prepare_destination(workspace: &Path, path: &str) -> Result<PathBuf, String> {
    let full = safe_resolve(workspace, path)?;
    if let Some(parent) = full.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    Ok(full)
}

pub fn create_file_exclusive(workspace: &Path, path: &str) -> Result<(), String> {
    let dst = prepare_destination(workspace, path)?;
    fs::File::create_new(dst).map(drop).map_err(|e| format!("Cannot create {path}: {e}"))
}

pub fn rename_file_exclusive(workspace: &Path, from: &str, to: &str) -> Result<(), String> {
    let src = safe_resolve(workspace, from)?;
    if !src.symlink_metadata().map_err(|e| e.to_string())?.is_file() {
        return Err("Only regular files can be renamed.".into());
    }
    let dst = prepare_destination(workspace, to)?;
    // Creating the second name is exclusive even if another writer races us.
    fs::hard_link(&src, dst).map_err(|e| format!("Cannot rename to {to}: {e}"))?;
    fs::remove_file(src).map_err(|e| format!("Both names exist. Cannot remove {from}: {e}"))
}

pub fn list_tree(workspace: &Path, max_entries: usize) -> Vec<TreeNode> {
    let mut out = Vec::new();
    if !workspace.is_dir() {
        return out;
    }
    walk_dir(workspace, workspace, 0, max_entries.clamp(20, 600), &mut out);
    out
}

fn walk_dir(root: &Path, dir: &Path, depth: usize, limit: usize, out: &mut Vec<TreeNode>) {
    if depth > MAX_DEPTH || out.len() >= limit {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut items: Vec<(bool, String, PathBuf)> = entries
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            if SKIP_DIRS.contains(&name.as_str()) || name.starts_with("._") {
                return None;
            }
            let path = e.path();
            let is_dir = path.is_dir();
            Some((is_dir, name, path))
        })
        .collect();
    items.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.to_lowercase().cmp(&b.1.to_lowercase())));
    for (is_dir, name, path) in items {
        if out.len() >= limit {
            break;
        }
        let rel = path.strip_prefix(root).unwrap_or(&path).to_string_lossy().replace('\\', "/");
        out.push(TreeNode { path: rel, name, is_dir, depth });
        if is_dir {
            walk_dir(root, &path, depth + 1, limit, out);
        }
    }
}

pub fn detect_language(path: &str) -> String {
    let ext = Path::new(path).extension().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "rs" => "rust",
        "ts" | "tsx" => "typescript",
        "js" | "jsx" | "mjs" | "cjs" => "javascript",
        "py" => "python",
        "json" => "json",
        "toml" => "toml",
        "yaml" | "yml" => "yaml",
        "md" => "markdown",
        "html" | "htm" => "html",
        "css" => "css",
        "sh" | "zsh" | "bash" => "shell",
        "sql" => "sql",
        "go" => "go",
        "swift" => "swift",
        _ => "text",
    }
    .to_string()
}

pub fn read_file_text(workspace: &Path, rel_path: &str) -> Result<IdeFileContent, String> {
    let full = safe_resolve(workspace, rel_path)?;
    let meta = fs::metadata(&full).map_err(|e| format!("Cannot read {rel_path}: {e}"))?;
    if meta.is_dir() {
        return Err(format!("{rel_path} is a directory."));
    }
    if meta.len() > MAX_FILE_BYTES {
        return Err(format!("{rel_path} exceeds 512 KB editor limit."));
    }
    let content = fs::read_to_string(&full).map_err(|e| format!("Not UTF-8 text: {e}"))?;
    let lines = content.lines().count().max(1);
    let bytes = content.len();
    Ok(IdeFileContent {
        path: rel_path.trim().trim_start_matches('/').to_string(),
        content,
        language: detect_language(rel_path),
        lines,
        bytes,
    })
}

pub fn write_file_text(workspace: &Path, rel_path: &str, content: &str) -> Result<PathBuf, String> {
    let full = safe_resolve(workspace, rel_path)?;
    if let Some(parent) = full.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed creating dir: {e}"))?;
    }
    fs::write(&full, content).map_err(|e| format!("Failed saving {rel_path}: {e}"))?;
    Ok(full)
}
