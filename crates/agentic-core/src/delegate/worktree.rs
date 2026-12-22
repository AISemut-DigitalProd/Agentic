use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::worktree_git::git;

pub const WORKTREE_DIR: &str = ".worktrees";
pub const BRANCH_PREFIX: &str = "hermes-subagent";
const DIR_PREFIX: &str = "subagent-";
const EXCLUDE_ENTRY: &str = ".worktrees/";
const EXCLUDE_GIT_PATH: &str = "info/exclude";
const INSPECTION_NOTE: &str = "Could not prove the worktree is clean; it was kept for inspection.";
const KEPT_NOTE: &str = "The worktree has changes or commits and was kept.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Worktree {
    pub repo: PathBuf,
    pub path: PathBuf,
    pub branch: String,
    pub base_commit: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeReport {
    pub path: PathBuf,
    pub branch: String,
    pub commits: usize,
    pub dirty: bool,
    pub pruned: bool,
    pub inspection_failed: bool,
    pub note: Option<String>,
}

impl WorktreeReport {
    pub fn to_json(&self) -> Value {
        json!({
            "path": self.path.display().to_string(),
            "branch": self.branch,
            "commits": self.commits,
            "dirty": self.dirty,
            "pruned": self.pruned,
        })
    }
}

fn sanitize_id(id: &str) -> String {
    id.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect()
}

fn ignore_worktrees(repo: &Path) {
    let Some(exclude) = git(repo, &["rev-parse", "--git-path", EXCLUDE_GIT_PATH]) else {
        return;
    };
    let exclude = repo.join(exclude);
    let existing = fs::read_to_string(&exclude).unwrap_or_default();
    if existing.lines().any(|line| line.trim() == EXCLUDE_ENTRY) {
        return;
    }
    if let Some(parent) = exclude.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(&exclude, format!("{existing}{EXCLUDE_ENTRY}\n"));
}

impl Worktree {
    pub fn create(repo: &Path, id: &str) -> Option<Self> {
        let repo = PathBuf::from(git(repo, &["rev-parse", "--show-toplevel"])?);
        let base_commit = git(&repo, &["rev-parse", "HEAD"])?;
        let name = format!("{DIR_PREFIX}{}", sanitize_id(id));
        let path = repo.join(WORKTREE_DIR).join(&name);
        let branch = format!("{BRANCH_PREFIX}/{name}");
        ignore_worktrees(&repo);
        let target = path.to_str()?;
        git(&repo, &["worktree", "add", target, "-b", &branch, "HEAD"])?;
        Some(Self {
            repo,
            path,
            branch,
            base_commit,
        })
    }

    pub fn context_note(&self) -> String {
        format!(
            "Work only inside the isolated git worktree at {} (branch {}). Commit your changes to that branch before finishing.",
            self.path.display(),
            self.branch
        )
    }

    pub fn finalize(&self) -> WorktreeReport {
        let mut report = WorktreeReport {
            path: self.path.clone(),
            branch: self.branch.clone(),
            commits: 0,
            dirty: false,
            pruned: false,
            inspection_failed: false,
            note: None,
        };
        if !self.path.exists() {
            report.pruned = true;
            return report;
        }
        let range = format!("{}..HEAD", self.base_commit);
        let commits = git(&self.path, &["rev-list", "--count", &range])
            .and_then(|count| count.parse::<usize>().ok());
        let status = git(&self.path, &["status", "--porcelain"]);
        let (Some(commits), Some(status)) = (commits, status) else {
            report.inspection_failed = true;
            report.note = Some(INSPECTION_NOTE.to_string());
            return report;
        };
        report.commits = commits;
        report.dirty = !status.is_empty();
        if commits > 0 || report.dirty {
            report.note = Some(KEPT_NOTE.to_string());
            return report;
        }
        report.pruned = self.prune();
        report
    }

    fn prune(&self) -> bool {
        let Some(target) = self.path.to_str() else {
            return false;
        };
        let removed = git(&self.repo, &["worktree", "remove", "--force", target]).is_some();
        let _ = git(&self.repo, &["branch", "-D", &self.branch]);
        removed
    }
}
