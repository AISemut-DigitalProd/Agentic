use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize};

use super::ledger::SweRunLedger;
use super::worktree_mgr::{WorktreeDiffBundle, WorktreeFileStat, commit_thread_changes, git_cmd, inspect_thread_diff};

const SECRET_MARKERS: &[(&str, &str)] = &[
    ("-----BEGIN PRIVATE KEY-----", "private_key"),
    ("-----BEGIN RSA PRIVATE KEY-----", "rsa_private_key"),
    ("-----BEGIN OPENSSH PRIVATE KEY-----", "ssh_private_key"),
    ("ghp_", "github_pat"),
    ("github_pat_", "github_pat"),
    ("AIzaSy", "google_api_key"),
    ("AKIA", "aws_access_key"),
    ("sk-proj-", "openai_api_key"),
    ("sk-ant-", "anthropic_api_key"),
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecretFinding {
    pub file: String,
    pub line: usize,
    pub rule: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrReadinessReport {
    pub ready: bool,
    pub secrets: Vec<SecretFinding>,
    pub forbidden_files: Vec<String>,
    pub gh_installed: bool,
    pub gh_authenticated: bool,
    pub suggested_title: String,
    pub suggested_body: String,
    pub diff: WorktreeDiffBundle,
}

pub fn scan_worktree_hygiene(
    worktree: &Path,
    files: &[WorktreeFileStat],
) -> (Vec<SecretFinding>, Vec<String>) {
    let mut secrets = Vec::new();
    let mut forbidden = Vec::new();
    for f in files {
        let name = Path::new(&f.path).file_name().and_then(|s| s.to_str()).unwrap_or("");
        if name == ".env" || name.starts_with(".env.") || name.starts_with("._") || name == ".DS_Store" || name == "id_rsa" {
            forbidden.push(f.path.clone());
        }
        let Ok(raw) = fs::read_to_string(worktree.join(&f.path)) else { continue };
        for (idx, line) in raw.lines().enumerate() {
            for (marker, rule) in SECRET_MARKERS {
                if line.contains(marker) {
                    secrets.push(SecretFinding { file: f.path.clone(), line: idx + 1, rule: (*rule).to_string() });
                }
            }
            if has_inline_secret_assignment(line) {
                secrets.push(SecretFinding { file: f.path.clone(), line: idx + 1, rule: "hardcoded_secret".into() });
            }
        }
    }
    (secrets, forbidden)
}

fn has_inline_secret_assignment(line: &str) -> bool {
    let low = line.to_ascii_lowercase();
    for key in ["api_key", "secret_key", "access_token", "client_secret"] {
        if let Some(pos) = low.find(key) {
            let rest = &line[pos + key.len()..];
            if let Some(eq) = rest.find(['=', ':']) {
                let val = rest[eq + 1..].trim().trim_matches(['"', '\'', ',', ';']);
                if val.len() >= 20 && !val.contains("REDACTED") && !val.contains("example") && !val.starts_with('$') {
                    return true;
                }
            }
        }
    }
    false
}

pub fn check_gh_status() -> (bool, bool) {
    let installed = Command::new("gh")
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    if !installed {
        return (false, false);
    }
    let authed = Command::new("gh")
        .args(["auth", "status"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    (true, authed)
}

pub fn prepare_pr_report(
    worktree: &Path,
    base_branch: &str,
    ledger: Option<&SweRunLedger>,
) -> Result<PrReadinessReport, String> {
    let diff = inspect_thread_diff(worktree, base_branch)?;
    let (secrets, forbidden_files) = scan_worktree_hygiene(worktree, &diff.files);
    let (gh_installed, gh_authenticated) = check_gh_status();
    let title = ledger
        .map(|l| format!("feat: {}", l.title.trim()))
        .filter(|s| s.len() > 6)
        .unwrap_or_else(|| format!("chore: merge {}", diff.branch));
    let body = build_pr_markdown(&diff, ledger);
    let ready = secrets.is_empty() && forbidden_files.is_empty() && (!diff.files.is_empty() || !diff.commits.is_empty());
    Ok(PrReadinessReport {
        ready,
        secrets,
        forbidden_files,
        gh_installed,
        gh_authenticated,
        suggested_title: title,
        suggested_body: body,
        diff,
    })
}

pub fn build_pr_markdown(diff: &WorktreeDiffBundle, ledger: Option<&SweRunLedger>) -> String {
    let mut out = Vec::new();
    out.push("## Summary".into());
    if let Some(l) = ledger {
        out.push(format!("- **Goal:** {}", l.goal));
        out.push(format!("- **Autonomous Cycles:** {} ({})", l.current_cycle, l.status));
    }
    out.push(format!("- **Branch:** `{}` -> `{}` (+{} / -{})", diff.branch, diff.base_branch, diff.total_added, diff.total_removed));
    out.push("\n## Changed Files".into());
    for f in &diff.files {
        out.push(format!("- `{}` [{}] (+{} / -{})", f.path, f.status, f.added, f.removed));
    }
    if let Some(l) = ledger && !l.cycles.is_empty() {
        out.push("\n## Verification Evidence".into());
        out.push(format!("- Command: `{}`", l.verify_cmd));
        for c in l.cycles.iter().rev().take(5).rev() {
            out.push(format!("- Cycle #{}: {} — `{}` ({}ms)", c.cycle, if c.verify_ok { "PASS" } else { "FAIL" }, c.summary, c.duration_ms));
        }
    }
    out.push("\n## Notes\n- Generated by MochiAgent Autonomous SWE Harness with Pre-PR Secret & Hygiene Gate.".into());
    out.join("\n")
}

pub fn create_github_pr(
    worktree: &Path,
    base_branch: &str,
    branch: &str,
    title: &str,
    body: &str,
    draft: bool,
) -> Result<String, String> {
    let report = prepare_pr_report(worktree, base_branch, None)?;
    if !report.secrets.is_empty() || !report.forbidden_files.is_empty() {
        return Err(format!(
            "Pre-PR Gate blocked: {} secret finding(s), {} forbidden file(s).",
            report.secrets.len(),
            report.forbidden_files.len()
        ));
    }
    if !report.gh_installed || !report.gh_authenticated {
        return Err("GitHub CLI (gh) must be installed and authenticated (`gh auth login`).".into());
    }
    let _ = commit_thread_changes(worktree, title)?;
    git_cmd(worktree, &["push", "-u", "origin", branch])?;
    let mut args = vec!["pr", "create", "--base", base_branch, "--head", branch, "--title", title, "--body", body];
    if draft {
        args.push("--draft");
    }
    let out = Command::new("gh")
        .args(&args)
        .current_dir(worktree)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("gh pr create failed: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if out.status.success() { Ok(stdout) } else { Err(if stderr.is_empty() { stdout } else { stderr }) }
}
