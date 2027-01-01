use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::ide::safe_resolve;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerifyProfile {
    pub ecosystem: String,
    pub check_cmd: String,
    pub test_cmd: String,
    pub lint_cmd: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerifyOutcome {
    pub command: String,
    pub ok: bool,
    pub exit_code: Option<i32>,
    pub timed_out: bool,
    pub duration_ms: u64,
    pub digest: String,
    pub raw_tail: String,
}

pub fn detect_verify_profile(workspace: &Path) -> VerifyProfile {
    if workspace.join("Cargo.toml").exists() {
        return VerifyProfile {
            ecosystem: "rust".into(),
            check_cmd: "CARGO_BUILD_JOBS=2 cargo check".into(),
            test_cmd: "CARGO_BUILD_JOBS=2 cargo test".into(),
            lint_cmd: "CARGO_BUILD_JOBS=2 cargo clippy --all-targets".into(),
        };
    }
    if workspace.join("package.json").exists() {
        let has_ts = workspace.join("tsconfig.json").exists();
        return VerifyProfile {
            ecosystem: if has_ts { "typescript" } else { "node" }.into(),
            check_cmd: if has_ts { "npx --no-install tsc --noEmit" } else { "npm run lint" }.into(),
            test_cmd: "npm test".into(),
            lint_cmd: "npm run lint".into(),
        };
    }
    if workspace.join("pyproject.toml").exists() || workspace.join("pytest.ini").exists() {
        return VerifyProfile {
            ecosystem: "python".into(),
            check_cmd: "python3 -m compileall -q .".into(),
            test_cmd: "pytest -q".into(),
            lint_cmd: "ruff check .".into(),
        };
    }
    if workspace.join("go.mod").exists() {
        return VerifyProfile {
            ecosystem: "go".into(),
            check_cmd: "go vet ./...".into(),
            test_cmd: "go test ./...".into(),
            lint_cmd: "go vet ./...".into(),
        };
    }
    if workspace.join("Makefile").exists() {
        return VerifyProfile {
            ecosystem: "make".into(),
            check_cmd: "make check".into(),
            test_cmd: "make test".into(),
            lint_cmd: "make lint".into(),
        };
    }
    VerifyProfile {
        ecosystem: "generic".into(),
        check_cmd: String::new(),
        test_cmd: String::new(),
        lint_cmd: String::new(),
    }
}

pub fn run_verify_cmd(workspace: &Path, command: &str, timeout_secs: u64) -> VerifyOutcome {
    let started = Instant::now();
    let limit = Duration::from_secs(timeout_secs.clamp(5, 600));
    let spawned = Command::new("/bin/sh")
        .args(["-c", command])
        .current_dir(workspace)
        .env("CARGO_BUILD_JOBS", "2")
        .env("CI", "1")
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let Ok(mut child) = spawned else {
        return VerifyOutcome {
            command: command.into(), ok: false, exit_code: None, timed_out: false,
            duration_ms: 0, digest: "Failed to spawn verification shell.".into(), raw_tail: String::new(),
        };
    };
    let mut timed_out = false;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if started.elapsed() >= limit => {
                timed_out = true;
                let _ = child.kill();
                let _ = child.wait();
                break;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(25)),
            Err(_) => break,
        }
    }
    let out = child.wait_with_output().ok();
    let exit_code = out.as_ref().and_then(|o| o.status.code());
    let ok = !timed_out && exit_code == Some(0);
    let combined = out
        .map(|o| format!("{}\n{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)))
        .unwrap_or_default();
    let digest = if timed_out {
        format!("Verification timed out after {}s.", limit.as_secs())
    } else if ok {
        "Verification passed.".into()
    } else {
        condense_error_digest(&combined)
    };
    let raw_tail: String = combined.chars().rev().take(2400).collect::<String>().chars().rev().collect();
    VerifyOutcome {
        command: command.into(),
        ok,
        exit_code,
        timed_out,
        duration_ms: started.elapsed().as_millis() as u64,
        digest,
        raw_tail,
    }
}

pub fn condense_error_digest(output: &str) -> String {
    let mut picked: Vec<&str> = output
        .lines()
        .map(str::trim_end)
        .filter(|l| {
            let low = l.to_ascii_lowercase();
            low.contains("error")
                || low.contains("failed")
                || low.contains("panicked")
                || low.contains("assertion")
                || low.contains("traceback")
                || low.contains("syntaxerror")
                || l.trim_start().starts_with("-->")
        })
        .take(35)
        .collect();
    if picked.is_empty() {
        picked = output.lines().rev().take(20).collect::<Vec<_>>().into_iter().rev().collect();
    }
    let joined = picked.join("\n");
    joined.chars().take(2400).collect()
}

pub fn extract_error_file_snippets(workspace: &Path, digest: &str, max_files: usize) -> String {
    let mut seen = HashSet::new();
    let mut blocks = Vec::new();
    let mut candidates: Vec<(String, usize)> = Vec::new();
    for pat in [r#"File "([^"]+)", line (\d+)"#, r"([A-Za-z0-9_./-]+\.[A-Za-z0-9]+):(\d+)"] {
        if let Ok(re) = Regex::new(pat) {
            for cap in re.captures_iter(digest) {
                if let (Some(p), Some(l)) = (cap.get(1), cap.get(2)) {
                    candidates.push((p.as_str().to_string(), l.as_str().parse().unwrap_or(1)));
                }
            }
        }
    }
    let prefix = workspace.to_string_lossy().to_string();
    for (raw_path, line_no) in candidates {
        let rel = raw_path.strip_prefix(&prefix).unwrap_or(&raw_path).trim_start_matches('/');
        if !seen.insert((rel.to_string(), line_no / 20)) { continue; }
        let Ok(full) = safe_resolve(workspace, rel) else { continue };
        let Ok(text) = fs::read_to_string(&full) else { continue };
        let lines: Vec<&str> = text.lines().collect();
        let (start, end) = (line_no.saturating_sub(15).max(1), (line_no + 15).min(lines.len()));
        let mut snippet = vec![format!("--- {rel} (around L{line_no}) ---")];
        for idx in start..=end {
            if let Some(l) = lines.get(idx - 1) { snippet.push(format!("{idx:4} | {l}")); }
        }
        blocks.push(snippet.join("\n"));
        if blocks.len() >= max_files.clamp(1, 4) { break; }
    }
    blocks.join("\n\n")
}
