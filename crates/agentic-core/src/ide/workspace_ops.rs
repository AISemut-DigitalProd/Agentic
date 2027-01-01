use std::fs;
use std::path::Path;
use std::process::Command;

use serde::Serialize;

use super::fs_ops::{list_tree, safe_resolve};

const MAX_SEARCH_FILE_BYTES: u64 = 256 * 1024;
const MAX_LINE_PREVIEW_CHARS: usize = 160;

#[derive(Debug, Clone, Serialize)]
pub struct SearchHit {
    pub path: String,
    pub line: usize,
    pub preview: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct GitFileStatus {
    pub code: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct GitStatusSummary {
    pub is_repo: bool,
    pub branch: String,
    pub files: Vec<GitFileStatus>,
}

pub fn create_folder_exclusive(workspace: &Path, rel_path: &str) -> Result<(), String> {
    let dst = safe_resolve(workspace, rel_path)?;
    if dst.exists() {
        return Err(format!("Already exists: {rel_path}"));
    }
    fs::create_dir_all(&dst).map_err(|e| format!("Cannot create folder {rel_path}: {e}"))
}

pub fn search_in_workspace(workspace: &Path, query: &str, max_hits: usize) -> Vec<SearchHit> {
    let needle = query.trim().to_ascii_lowercase();
    if needle.is_empty() || !workspace.is_dir() {
        return Vec::new();
    }
    let limit = max_hits.clamp(1, 200);
    let mut hits = Vec::new();
    for node in list_tree(workspace, 600) {
        if node.is_dir || hits.len() >= limit {
            continue;
        }
        let Ok(full) = safe_resolve(workspace, &node.path) else {
            continue;
        };
        let Ok(meta) = fs::metadata(&full) else {
            continue;
        };
        if meta.len() > MAX_SEARCH_FILE_BYTES {
            continue;
        }
        let Ok(text) = fs::read_to_string(&full) else {
            continue;
        };
        for (idx, line) in text.lines().enumerate() {
            if hits.len() >= limit {
                break;
            }
            if line.to_ascii_lowercase().contains(&needle) {
                let preview = line.trim().chars().take(MAX_LINE_PREVIEW_CHARS).collect();
                hits.push(SearchHit {
                    path: node.path.clone(),
                    line: idx + 1,
                    preview,
                });
            }
        }
    }
    hits
}

pub fn git_status_summary(workspace: &Path) -> GitStatusSummary {
    let branch_out = Command::new("git")
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .current_dir(workspace)
        .output();
    let Ok(branch_out) = branch_out else {
        return GitStatusSummary { is_repo: false, branch: String::new(), files: Vec::new() };
    };
    if !branch_out.status.success() {
        return GitStatusSummary { is_repo: false, branch: String::new(), files: Vec::new() };
    }
    let branch = String::from_utf8_lossy(&branch_out.stdout).trim().to_string();
    let status_out = Command::new("git")
        .args(["status", "--porcelain=v1", "-uall"])
        .current_dir(workspace)
        .output();
    let mut files = Vec::new();
    if let Ok(out) = status_out && out.status.success() {
        for line in String::from_utf8_lossy(&out.stdout).lines().take(120) {
            if line.len() < 4 {
                continue;
            }
            let code = line[..2].trim().to_string();
            let path = line[3..].trim().to_string();
            if !path.is_empty() {
                files.push(GitFileStatus { code, path });
            }
        }
    }
    GitStatusSummary { is_repo: true, branch, files }
}

pub fn git_file_diff(workspace: &Path, rel_path: &str) -> Result<String, String> {
    let _ = safe_resolve(workspace, rel_path)?;
    let out = Command::new("git")
        .args(["diff", "--", rel_path])
        .current_dir(workspace)
        .output()
        .map_err(|e| e.to_string())?;
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

pub fn git_commit_all(workspace: &Path, message: &str) -> Result<String, String> {
    let msg = message.trim();
    if msg.is_empty() {
        return Err("Commit message is required.".into());
    }
    let add = Command::new("git")
        .args(["add", "-A"])
        .current_dir(workspace)
        .output()
        .map_err(|e| e.to_string())?;
    if !add.status.success() {
        return Err(String::from_utf8_lossy(&add.stderr).trim().to_string());
    }
    let commit = Command::new("git")
        .args(["commit", "-m", msg])
        .current_dir(workspace)
        .output()
        .map_err(|e| e.to_string())?;
    if !commit.status.success() {
        let stderr = String::from_utf8_lossy(&commit.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&commit.stdout).trim().to_string();
        return Err(if stderr.is_empty() { stdout } else { stderr });
    }
    Ok(String::from_utf8_lossy(&commit.stdout).trim().to_string())
}
