use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize};

use crate::ide::{DiffSummary, compute_line_diff, safe_resolve};

const WORKTREE_ROOT: &str = ".worktrees";
const BRANCH_NS: &str = "mochi";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorktreeFileStat {
    pub path: String,
    pub status: String,
    pub added: usize,
    pub removed: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorktreeDiffBundle {
    pub branch: String,
    pub base_branch: String,
    pub commits: Vec<String>,
    pub files: Vec<WorktreeFileStat>,
    pub total_added: usize,
    pub total_removed: usize,
}

pub fn git_cmd(dir: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("git spawn failed: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if out.status.success() {
        Ok(stdout)
    } else {
        Err(if stderr.is_empty() { format!("git {:?} failed", args) } else { stderr })
    }
}

pub fn ensure_worktree_excluded(repo: &Path) {
    let Ok(rel) = git_cmd(repo, &["rev-parse", "--git-path", "info/exclude"]) else { return };
    let exclude = repo.join(rel);
    let existing = fs::read_to_string(&exclude).unwrap_or_default();
    if existing.lines().any(|l| l.trim() == ".worktrees/") { return; }
    if let Some(parent) = exclude.parent() { let _ = fs::create_dir_all(parent); }
    let sep = if existing.is_empty() || existing.ends_with('\n') { "" } else { "\n" };
    let _ = fs::write(&exclude, format!("{existing}{sep}.worktrees/\n"));
}

pub fn create_thread_worktree(
    repo_dir: &Path,
    thread_id: &str,
    requested_base: Option<&str>,
) -> Result<(PathBuf, PathBuf, String, String), String> {
    let repo_root = PathBuf::from(git_cmd(repo_dir, &["rev-parse", "--show-toplevel"])?);
    let base_branch = match requested_base.map(str::trim).filter(|s| !s.is_empty()) {
        Some(b) => b.to_string(),
        None => git_cmd(&repo_root, &["rev-parse", "--abbrev-ref", "HEAD"])
            .unwrap_or_else(|_| "HEAD".into()),
    };
    let clean: String = thread_id
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c.to_ascii_lowercase() } else { '-' })
        .take(40)
        .collect();
    if clean.is_empty() {
        return Err("Invalid thread id for worktree.".into());
    }
    let wt_path = repo_root.join(WORKTREE_ROOT).join(format!("mochi-{clean}"));
    let branch = format!("{BRANCH_NS}/{clean}");
    ensure_worktree_excluded(&repo_root);
    let target = wt_path.to_str().ok_or("Invalid worktree path")?;
    git_cmd(&repo_root, &["worktree", "add", target, "-b", &branch, &base_branch])?;
    Ok((repo_root, wt_path, base_branch, branch))
}

pub fn inspect_thread_diff(worktree: &Path, base_branch: &str) -> Result<WorktreeDiffBundle, String> {
    let branch = git_cmd(worktree, &["rev-parse", "--abbrev-ref", "HEAD"]).unwrap_or_default();
    let base = if base_branch.trim().is_empty() { "HEAD" } else { base_branch.trim() };
    let range = format!("{base}..HEAD");
    let commits: Vec<String> = git_cmd(worktree, &["log", "--oneline", "-n", "20", &range])
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect();

    let mut files = Vec::new();
    let mut total_added = 0usize;
    let mut total_removed = 0usize;
    let numstat = git_cmd(worktree, &["diff", "--numstat", base]).unwrap_or_default();
    for line in numstat.lines() {
        let mut parts = line.split('\t');
        let (Some(a), Some(r), Some(path)) = (parts.next(), parts.next(), parts.next()) else { continue };
        let added = a.parse::<usize>().unwrap_or(0);
        let removed = r.parse::<usize>().unwrap_or(0);
        total_added += added;
        total_removed += removed;
        files.push(WorktreeFileStat { path: path.to_string(), status: "M".into(), added, removed });
    }

    let untracked = git_cmd(worktree, &["ls-files", "--others", "--exclude-standard"]).unwrap_or_default();
    for rel in untracked.lines().map(str::trim).filter(|s| !s.is_empty()) {
        if files.iter().any(|f| f.path == rel) { continue; }
        let added = fs::read_to_string(worktree.join(rel)).map(|s| s.lines().count()).unwrap_or(0);
        total_added += added;
        files.push(WorktreeFileStat { path: rel.to_string(), status: "A".into(), added, removed: 0 });
    }

    Ok(WorktreeDiffBundle { branch, base_branch: base.into(), commits, files, total_added, total_removed })
}

pub fn file_visual_diff(worktree: &Path, base_branch: &str, rel_path: &str) -> Result<DiffSummary, String> {
    let full = safe_resolve(worktree, rel_path)?;
    let base = if base_branch.trim().is_empty() { "HEAD" } else { base_branch.trim() };
    let spec = format!("{base}:{rel_path}");
    let original = git_cmd(worktree, &["show", &spec]).unwrap_or_default();
    let proposed = if full.exists() { fs::read_to_string(&full).unwrap_or_default() } else { String::new() };
    Ok(compute_line_diff(&original, &proposed))
}

pub fn commit_thread_changes(worktree: &Path, message: &str) -> Result<String, String> {
    let status = git_cmd(worktree, &["status", "--porcelain"])?;
    if status.trim().is_empty() {
        return Ok("Working tree already clean.".into());
    }
    git_cmd(worktree, &["add", "-A"])?;
    git_cmd(worktree, &["commit", "-m", message])
}

pub fn squash_merge_thread(
    repo_root: &Path,
    base_branch: &str,
    thread_branch: &str,
    commit_msg: &str,
) -> Result<String, String> {
    let porcelain = git_cmd(repo_root, &["status", "--porcelain"])?;
    if !porcelain.trim().is_empty() {
        return Err("Base repository has uncommitted changes. Commit or stash them before merging.".into());
    }
    let current = git_cmd(repo_root, &["rev-parse", "--abbrev-ref", "HEAD"])?;
    if current != base_branch && !base_branch.is_empty() && base_branch != "HEAD" {
        git_cmd(repo_root, &["checkout", base_branch])?;
    }
    if let Err(err) = git_cmd(repo_root, &["merge", "--squash", thread_branch]) {
        let _ = git_cmd(repo_root, &["reset", "--hard", "HEAD"]);
        return Err(format!("Squash merge conflict (aborted cleanly): {err}"));
    }
    git_cmd(repo_root, &["commit", "-m", commit_msg])
}

pub fn prune_thread_worktree(repo_root: &Path, worktree: &Path, branch: &str) -> Result<(), String> {
    if worktree.exists() {
        let target = worktree.to_str().ok_or("Invalid worktree path")?;
        let _ = git_cmd(repo_root, &["worktree", "remove", "--force", target]);
    }
    if !branch.trim().is_empty() {
        let _ = git_cmd(repo_root, &["branch", "-D", branch]);
    }
    Ok(())
}
