use std::path::Path;
use std::process::Command;

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticItem {
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub severity: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DiagnosticsReport {
    pub tool: String,
    pub ok: bool,
    pub items: Vec<DiagnosticItem>,
    pub raw_summary: String,
}

pub fn run_diagnostics(workspace: &Path, active_file: Option<&str>) -> DiagnosticsReport {
    if let Some(rel) = active_file.filter(|s| !s.trim().is_empty()) {
        if rel.ends_with(".js") || rel.ends_with(".mjs") || rel.ends_with(".cjs") {
            return check_node_file(workspace, rel);
        }
        if rel.ends_with(".py") {
            return check_python_file(workspace, rel);
        }
    }
    if workspace.join("Cargo.toml").exists() {
        return check_cargo(workspace);
    }
    if workspace.join("tsconfig.json").exists() {
        return check_tsc(workspace);
    }
    DiagnosticsReport {
        tool: "none".into(),
        ok: true,
        items: Vec::new(),
        raw_summary: "No Cargo.toml, tsconfig.json, JS, or Python file detected.".into(),
    }
}

pub fn run_workspace_syntax_check(workspace: &Path) -> DiagnosticsReport {
    if workspace.join("Cargo.toml").exists() {
        return check_cargo(workspace);
    }
    if workspace.join("tsconfig.json").exists() {
        return check_tsc(workspace);
    }
    let mut items = Vec::new();
    let mut checked = 0usize;
    for node in super::fs_ops::list_tree(workspace, 120) {
        if node.is_dir || checked >= 25 {
            continue;
        }
        let rel = &node.path;
        let rep = if rel.ends_with(".js") || rel.ends_with(".mjs") || rel.ends_with(".cjs") {
            Some(check_node_file(workspace, rel))
        } else if rel.ends_with(".py") {
            Some(check_python_file(workspace, rel))
        } else {
            None
        };
        if let Some(r) = rep {
            checked += 1;
            if !r.ok {
                items.extend(r.items);
            }
        }
    }
    if checked == 0 {
        return DiagnosticsReport {
            tool: "none".into(),
            ok: true,
            items: Vec::new(),
            raw_summary: "No checkable JS/Python/Rust/TS files detected.".into(),
        };
    }
    let ok = items.is_empty();
    let summary = if ok {
        format!("Syntax check passed on {checked} file(s).")
    } else {
        format!("Found {} error(s) across {checked} file(s).", items.len())
    };
    DiagnosticsReport {
        tool: "auto-syntax-check".into(),
        ok,
        items,
        raw_summary: summary,
    }
}

fn check_cargo(workspace: &Path) -> DiagnosticsReport {
    let output = Command::new("cargo")
        .args(["check", "--message-format=json", "--quiet"])
        .current_dir(workspace)
        .env("CARGO_BUILD_JOBS", "2")
        .output();
    let Ok(out) = output else {
        return DiagnosticsReport { tool: "cargo".into(), ok: false, items: Vec::new(), raw_summary: "cargo not available.".into() };
    };
    let stdout = String::from_utf8_lossy(&out.stdout);
    let mut items = Vec::new();
    for line in stdout.lines() {
        let Ok(val) = serde_json::from_str::<Value>(line) else { continue };
        if val["reason"].as_str() != Some("compiler-message") { continue; }
        let msg = &val["message"];
        let sev = msg["level"].as_str().unwrap_or("warning");
        if sev != "error" && sev != "warning" { continue; }
        let text = msg["message"].as_str().unwrap_or_default().to_string();
        let span = msg["spans"].as_array().and_then(|arr| arr.iter().find(|s| s["is_primary"].as_bool() == Some(true)).or(arr.first()));
        let file = span.and_then(|s| s["file_name"].as_str()).unwrap_or("").to_string();
        let line_no = span.and_then(|s| s["line_start"].as_u64()).unwrap_or(1) as usize;
        let col_no = span.and_then(|s| s["column_start"].as_u64()).unwrap_or(1) as usize;
        items.push(DiagnosticItem { file, line: line_no, column: col_no, severity: sev.into(), message: text });
        if items.len() >= 40 { break; }
    }
    let has_err = items.iter().any(|d| d.severity == "error") || !out.status.success();
    let summary = if has_err { format!("cargo check found {} diagnostic(s)", items.len()) } else { "cargo check passed cleanly.".into() };
    DiagnosticsReport { tool: "cargo check".into(), ok: !has_err, items, raw_summary: summary }
}

fn check_tsc(workspace: &Path) -> DiagnosticsReport {
    let output = Command::new("npx")
        .args(["--no-install", "tsc", "--noEmit", "--pretty", "false"])
        .current_dir(workspace)
        .output();
    let Ok(out) = output else {
        return DiagnosticsReport { tool: "tsc".into(), ok: false, items: Vec::new(), raw_summary: "tsc not available.".into() };
    };
    let combined = format!("{}\n{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    let mut items = Vec::new();
    for line in combined.lines() {
        if let Some((head, msg)) = line.split_once("): ")
            && let Some((file, coords)) = head.rsplit_once('(')
            && let Some((l, c)) = coords.split_once(',')
        {
            let sev = if msg.starts_with("error") { "error" } else { "warning" };
            items.push(DiagnosticItem {
                file: file.trim().into(),
                line: l.trim().parse().unwrap_or(1),
                column: c.trim().parse().unwrap_or(1),
                severity: sev.into(),
                message: msg.trim().into(),
            });
        }
    }
    DiagnosticsReport {
        tool: "tsc --noEmit".into(),
        ok: out.status.success() && items.is_empty(),
        items,
        raw_summary: if out.status.success() { "TypeScript check passed.".into() } else { "TypeScript errors found.".into() },
    }
}

fn check_node_file(workspace: &Path, rel: &str) -> DiagnosticsReport {
    let out = Command::new("node").args(["--check", rel]).current_dir(workspace).output();
    let Ok(out) = out else {
        return DiagnosticsReport { tool: "node --check".into(), ok: false, items: Vec::new(), raw_summary: "node not available.".into() };
    };
    if out.status.success() {
        return DiagnosticsReport { tool: "node --check".into(), ok: true, items: Vec::new(), raw_summary: format!("{rel} syntax OK.") };
    }
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    let line_no = stderr.lines().next().and_then(|l| l.rsplit(':').next()).and_then(|n| n.trim().parse().ok()).unwrap_or(1);
    let items = vec![DiagnosticItem { file: rel.into(), line: line_no, column: 1, severity: "error".into(), message: stderr.clone() }];
    DiagnosticsReport { tool: "node --check".into(), ok: false, items, raw_summary: stderr }
}

fn check_python_file(workspace: &Path, rel: &str) -> DiagnosticsReport {
    let out = Command::new("python3").args(["-m", "py_compile", rel]).current_dir(workspace).output();
    let Ok(out) = out else {
        return DiagnosticsReport { tool: "py_compile".into(), ok: false, items: Vec::new(), raw_summary: "python3 not available.".into() };
    };
    if out.status.success() {
        return DiagnosticsReport { tool: "py_compile".into(), ok: true, items: Vec::new(), raw_summary: format!("{rel} syntax OK.") };
    }
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    let items = vec![DiagnosticItem { file: rel.into(), line: 1, column: 1, severity: "error".into(), message: stderr.clone() }];
    DiagnosticsReport { tool: "py_compile".into(), ok: false, items, raw_summary: stderr }
}

pub fn build_fim_prompt(path: &str, prefix: &str, suffix: &str) -> (String, String) {
    let pre_tail: String = prefix.chars().rev().take(2400).collect::<String>().chars().rev().collect();
    let suf_head: String = suffix.chars().take(800).collect();
    let sys = "You are a Tab Supercomplete FIM engine. Output ONLY the exact code to insert at <CURSOR>. No explanations, no markdown fences, max 6 concise lines.".to_string();
    let usr = format!("File: {path}\n<PREFIX>\n{pre_tail}\n</PREFIX>\n<CURSOR>\n<SUFFIX>\n{suf_head}\n</SUFFIX>");
    (sys, usr)
}

pub fn build_inline_prompt(path: &str, instruction: &str, content: &str, selection: Option<&str>) -> (String, String) {
    let sys = "You are an expert code editor. Apply the user's inline edit instruction cleanly. Return ONLY the complete updated file content with no markdown fences or commentary.".to_string();
    let focus = selection.filter(|s| !s.trim().is_empty()).map(|s| format!("\nFocused snippet:\n{s}\n")).unwrap_or_default();
    let usr = format!("File: {path}\nInstruction: {instruction}{focus}\nCurrent file:\n{content}");
    (sys, usr)
}

pub fn build_autofix_prompt(path: &str, content: &str, diagnostics: &[DiagnosticItem]) -> (String, String) {
    let sys = "You are a surgical Diagnostic Auto-Fix engine. Fix ONLY the reported compiler/lint diagnostics while preserving existing style and behavior. Return ONLY the complete updated file content with no markdown fences.".to_string();
    let diag_lines: Vec<String> = diagnostics.iter().map(|d| format!("- {}:{} [{}] {}", d.file, d.line, d.severity, d.message)).collect();
    let usr = format!("File: {path}\nDiagnostics:\n{}\n\nCurrent file:\n{content}", diag_lines.join("\n"));
    (sys, usr)
}

pub fn strip_code_fences(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed.strip_prefix("```") {
        let after_lang = rest.find('\n').map(|i| &rest[i + 1..]).unwrap_or(rest);
        return after_lang.strip_suffix("```").unwrap_or(after_lang).trim_matches('\n').to_string();
    }
    trimmed.to_string()
}
