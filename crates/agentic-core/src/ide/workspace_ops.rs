use std::fs;
use std::path::Path;
use std::process::Command;

use serde::Serialize;

use super::fs_ops::{list_tree, safe_resolve};

const MAX_SEARCH_FILE_BYTES: u64 = 256 * 1024;
const MAX_LINE_PREVIEW_CHARS: usize = 160;
const MAX_DIFF_PREVIEW_BYTES: usize = 32 * 1024;
const MAX_GRAPH_COMMITS: usize = 25;
const DEFAULT_GITIGNORE: &str = "node_modules/\ndist/\ntarget/\n.DS_Store\n.env\n.env.*\n*.log\n";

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
    pub staged: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct GitCommitNode {
    pub hash: String,
    pub short: String,
    pub subject: String,
    pub refs: String,
    pub parents: Vec<String>,
    pub author: String,
    pub rel_time: String,
    pub is_head: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct GitStatusSummary {
    pub is_repo: bool,
    pub has_commits: bool,
    pub branch: String,
    pub has_remote: bool,
    pub remote_url: String,
    pub ahead: u32,
    pub behind: u32,
    pub files: Vec<GitFileStatus>,
    pub staged_files: Vec<GitFileStatus>,
    pub unstaged_files: Vec<GitFileStatus>,
    pub commits: Vec<GitCommitNode>,
}

impl GitStatusSummary {
    fn not_a_repo() -> Self {
        Self {
            is_repo: false,
            has_commits: false,
            branch: String::new(),
            has_remote: false,
            remote_url: String::new(),
            ahead: 0,
            behind: 0,
            files: Vec::new(),
            staged_files: Vec::new(),
            unstaged_files: Vec::new(),
            commits: Vec::new(),
        }
    }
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

fn git_cmd(workspace: &Path, args: &[&str]) -> Result<std::process::Output, String> {
    Command::new("git")
        .args(args)
        .current_dir(workspace)
        .output()
        .map_err(|e| e.to_string())
}

fn git_err(out: &std::process::Output) -> String {
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if stderr.is_empty() { stdout } else { stderr }
}

fn git_ok_stdout(workspace: &Path, args: &[&str]) -> Option<String> {
    let out = git_cmd(workspace, args).ok()?;
    if out.status.success() {
        Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        None
    }
}

pub fn git_status_summary(workspace: &Path) -> GitStatusSummary {
    let inside = git_ok_stdout(workspace, &["rev-parse", "--is-inside-work-tree"])
        .is_some_and(|s| s == "true");
    if !inside {
        return GitStatusSummary::not_a_repo();
    }
    let has_commits = git_ok_stdout(workspace, &["rev-parse", "--verify", "HEAD"]).is_some();
    let branch = git_ok_stdout(workspace, &["symbolic-ref", "--short", "HEAD"])
        .or_else(|| git_ok_stdout(workspace, &["rev-parse", "--short", "HEAD"]))
        .unwrap_or_else(|| "main".to_string());

    let remote_url = git_ok_stdout(workspace, &["remote", "get-url", "origin"]).unwrap_or_default();
    let has_remote = !remote_url.is_empty();

    let (ahead, behind) = if has_commits && has_remote {
        git_ok_stdout(workspace, &["rev-list", "--left-right", "--count", "@{u}...HEAD"])
            .and_then(|s| {
                let mut it = s.split_whitespace();
                let b = it.next()?.parse::<u32>().ok()?;
                let a = it.next()?.parse::<u32>().ok()?;
                Some((a, b))
            })
            .unwrap_or((0, 0))
    } else {
        (0, 0)
    };

    let mut staged_files = Vec::new();
    let mut unstaged_files = Vec::new();
    let mut files = Vec::new();
    if let Ok(out) = git_cmd(workspace, &["status", "--porcelain=v1", "-uall"])
        && out.status.success()
    {
        for line in String::from_utf8_lossy(&out.stdout).lines().take(200) {
            if line.len() < 4 {
                continue;
            }
            let x = line.chars().next().unwrap_or(' ');
            let y = line.chars().nth(1).unwrap_or(' ');
            let path = line[3..].trim().trim_matches('"').to_string();
            if path.is_empty() {
                continue;
            }
            let is_untracked = x == '?' && y == '?';
            if is_untracked {
                let item = GitFileStatus { code: "U".into(), path: path.clone(), staged: false };
                unstaged_files.push(item.clone());
                files.push(item);
                continue;
            }
            if x != ' ' {
                let item = GitFileStatus { code: x.to_string(), path: path.clone(), staged: true };
                staged_files.push(item);
            }
            if y != ' ' {
                let item = GitFileStatus { code: y.to_string(), path: path.clone(), staged: false };
                unstaged_files.push(item);
            }
            let badge = if y != ' ' { y } else { x };
            files.push(GitFileStatus { code: badge.to_string(), path, staged: y == ' ' && x != ' ' });
        }
    }

    let commits = if has_commits {
        git_commit_graph(workspace, MAX_GRAPH_COMMITS)
    } else {
        Vec::new()
    };

    GitStatusSummary {
        is_repo: true,
        has_commits,
        branch,
        has_remote,
        remote_url,
        ahead,
        behind,
        files,
        staged_files,
        unstaged_files,
        commits,
    }
}

fn git_commit_graph(workspace: &Path, limit: usize) -> Vec<GitCommitNode> {
    let lim = limit.clamp(1, 60).to_string();
    let sep = "\x1f";
    let fmt = format!("%H{sep}%h{sep}%s{sep}%D{sep}%P{sep}%an{sep}%cr");
    let Some(raw) = git_ok_stdout(
        workspace,
        &["log", "-n", &lim, &format!("--format={fmt}")],
    ) else {
        return Vec::new();
    };
    raw.lines()
        .enumerate()
        .filter_map(|(idx, line)| {
            let parts: Vec<&str> = line.split(sep).collect();
            if parts.len() < 7 {
                return None;
            }
            let parents: Vec<String> = parts[4]
                .split_whitespace()
                .map(str::to_string)
                .collect();
            Some(GitCommitNode {
                hash: parts[0].to_string(),
                short: parts[1].to_string(),
                subject: parts[2].to_string(),
                refs: parts[3].to_string(),
                parents,
                author: parts[5].to_string(),
                rel_time: parts[6].to_string(),
                is_head: idx == 0,
            })
        })
        .collect()
}

pub fn git_init_repo(workspace: &Path) -> Result<String, String> {
    let out = git_cmd(workspace, &["init", "-b", "main"])
        .or_else(|_| git_cmd(workspace, &["init"]))?;
    if !out.status.success() {
        let fallback = git_cmd(workspace, &["init"])?;
        if !fallback.status.success() {
            return Err(git_err(&fallback));
        }
    }
    let gi = workspace.join(".gitignore");
    if !gi.exists() {
        let _ = fs::write(&gi, DEFAULT_GITIGNORE);
    }
    Ok("Initialized Git repository on branch 'main'.".into())
}

pub fn git_stage_file(workspace: &Path, rel_path: &str) -> Result<String, String> {
    let _ = safe_resolve(workspace, rel_path)?;
    let out = git_cmd(workspace, &["add", "--", rel_path])?;
    if !out.status.success() {
        return Err(git_err(&out));
    }
    Ok(format!("Staged {rel_path}"))
}

pub fn git_stage_all(workspace: &Path) -> Result<String, String> {
    let out = git_cmd(workspace, &["add", "-A"])?;
    if !out.status.success() {
        return Err(git_err(&out));
    }
    Ok("Staged all changes.".into())
}

pub fn git_unstage_file(workspace: &Path, rel_path: &str) -> Result<String, String> {
    let _ = safe_resolve(workspace, rel_path)?;
    let has_head = git_ok_stdout(workspace, &["rev-parse", "--verify", "HEAD"]).is_some();
    let out = if has_head {
        git_cmd(workspace, &["reset", "HEAD", "--", rel_path])?
    } else {
        git_cmd(workspace, &["rm", "--cached", "--", rel_path])?
    };
    if !out.status.success() {
        return Err(git_err(&out));
    }
    Ok(format!("Unstaged {rel_path}"))
}

pub fn git_unstage_all(workspace: &Path) -> Result<String, String> {
    let has_head = git_ok_stdout(workspace, &["rev-parse", "--verify", "HEAD"]).is_some();
    let out = if has_head {
        git_cmd(workspace, &["reset", "HEAD"])?
    } else {
        git_cmd(workspace, &["rm", "-r", "--cached", "."])?
    };
    if !out.status.success() {
        return Err(git_err(&out));
    }
    Ok("Unstaged all changes.".into())
}

pub fn git_discard_file(workspace: &Path, rel_path: &str, untracked: bool) -> Result<String, String> {
    let full = safe_resolve(workspace, rel_path)?;
    if untracked {
        if full.is_file() {
            fs::remove_file(&full).map_err(|e| e.to_string())?;
        }
        return Ok(format!("Removed untracked file {rel_path}"));
    }
    let out = git_cmd(workspace, &["restore", "--", rel_path])
        .or_else(|_| git_cmd(workspace, &["checkout", "--", rel_path]))?;
    if !out.status.success() {
        let fb = git_cmd(workspace, &["checkout", "--", rel_path])?;
        if !fb.status.success() {
            return Err(git_err(&fb));
        }
    }
    Ok(format!("Discarded changes in {rel_path}"))
}

pub fn git_file_diff(workspace: &Path, rel_path: &str) -> Result<String, String> {
    git_file_diff_mode(workspace, rel_path, false)
}

pub fn git_file_diff_mode(workspace: &Path, rel_path: &str, staged: bool) -> Result<String, String> {
    let full = safe_resolve(workspace, rel_path)?;
    let args = if staged {
        vec!["diff", "--cached", "--", rel_path]
    } else {
        vec!["diff", "--", rel_path]
    };
    let out = git_cmd(workspace, &args)?;
    let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
    if text.trim().is_empty() && !staged && full.is_file() {
        if let Ok(raw) = fs::read_to_string(&full) {
            let mut buf = format!("--- /dev/null\n+++ b/{rel_path}\n@@ -0,0 +1,{} @@\n", raw.lines().count());
            for line in raw.lines().take(400) {
                buf.push('+');
                buf.push_str(line);
                buf.push('\n');
                if buf.len() >= MAX_DIFF_PREVIEW_BYTES {
                    buf.push_str("… (truncated)\n");
                    break;
                }
            }
            text = buf;
        }
    }
    Ok(text)
}

pub fn git_diff_summary_for_ai(workspace: &Path) -> String {
    let staged = git_ok_stdout(workspace, &["diff", "--cached", "--stat"]).unwrap_or_default();
    let staged_patch = git_ok_stdout(workspace, &["diff", "--cached", "-U2"]).unwrap_or_default();
    let body = if !staged.is_empty() {
        format!("STAGED STAT:\n{staged}\n\nDIFF:\n{staged_patch}")
    } else {
        let stat = git_ok_stdout(workspace, &["diff", "--stat"]).unwrap_or_default();
        let patch = git_ok_stdout(workspace, &["diff", "-U2"]).unwrap_or_default();
        let status = git_ok_stdout(workspace, &["status", "--short"]).unwrap_or_default();
        format!("STATUS:\n{status}\n\nSTAT:\n{stat}\n\nDIFF:\n{patch}")
    };
    body.chars().take(6000).collect()
}

pub fn git_commit_all(workspace: &Path, message: &str) -> Result<String, String> {
    let msg = message.trim();
    if msg.is_empty() {
        return Err("Commit message is required.".into());
    }
    // Commit staged files if any are staged; otherwise stage all and commit
    let has_staged = git_ok_stdout(workspace, &["diff", "--cached", "--name-only"])
        .is_some_and(|s| !s.is_empty());
    if !has_staged {
        let add = git_cmd(workspace, &["add", "-A"])?;
        if !add.status.success() {
            return Err(git_err(&add));
        }
    }
    let commit = git_cmd(workspace, &["commit", "-m", msg])?;
    if !commit.status.success() {
        return Err(git_err(&commit));
    }
    Ok(String::from_utf8_lossy(&commit.stdout).trim().to_string())
}

pub fn git_fetch(workspace: &Path) -> Result<String, String> {
    let out = git_cmd(workspace, &["fetch", "--all", "--prune"])?;
    if !out.status.success() { return Err(git_err(&out)); }
    Ok("Fetched remote updates.".into())
}

pub fn git_pull(workspace: &Path) -> Result<String, String> {
    let out = git_cmd(workspace, &["pull", "--ff-only"])?;
    if !out.status.success() { return Err(git_err(&out)); }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    Ok(if s.is_empty() { "Already up to date.".into() } else { s })
}

pub fn git_push(workspace: &Path) -> Result<String, String> {
    let out = git_cmd(workspace, &["push"])?;
    if !out.status.success() { return Err(git_err(&out)); }
    let s = git_err(&out);
    Ok(if s.is_empty() { "Pushed to remote.".into() } else { s })
}
