use std::fs;
use std::io::Read;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

const BUILD_TIMEOUT: Duration = Duration::from_secs(45);
const CARGO_TIMEOUT: Duration = Duration::from_secs(60);

fn run_command_with_timeout(mut cmd: Command, timeout: Duration) -> Result<Output, String> {
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| e.to_string())?;
    let stdout_handle = child.stdout.take().map(|mut r| {
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = r.read_to_end(&mut buf);
            buf
        })
    });
    let stderr_handle = child.stderr.take().map(|mut r| {
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = r.read_to_end(&mut buf);
            buf
        })
    });
    let deadline = Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) if Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("Validation command timed out after {}s.", timeout.as_secs()));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(80)),
            Err(e) => return Err(e.to_string()),
        }
    };
    let stdout = stdout_handle.and_then(|h| h.join().ok()).unwrap_or_default();
    let stderr = stderr_handle.and_then(|h| h.join().ok()).unwrap_or_default();
    Ok(Output { status, stdout, stderr })
}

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
        if rel.ends_with(".json") {
            return check_json_file(workspace, rel);
        }
        if rel.ends_with(".html") || rel.ends_with(".htm") {
            return check_html_refs(workspace, rel);
        }
        if rel.ends_with(".jsx") || rel.ends_with(".tsx") || rel.ends_with(".ts") {
            return check_brace_balance_file(workspace, rel);
        }
    }
    run_workspace_syntax_check(workspace)
}

pub fn run_workspace_syntax_check(workspace: &Path) -> DiagnosticsReport {
    if workspace.join("Cargo.toml").exists() {
        return check_cargo(workspace);
    }
    if workspace.join("tsconfig.json").exists() && workspace.join("node_modules").is_dir() {
        return check_tsc(workspace);
    }
    let mut items = Vec::new();
    let mut checked = 0usize;
    let mut tools = Vec::new();

    for node in super::fs_ops::list_tree(workspace, 180) {
        if node.is_dir || checked >= 40 || items.len() >= 30 {
            continue;
        }
        let rel = &node.path;
        let rep = if rel.ends_with(".json") {
            Some(check_json_file(workspace, rel))
        } else if rel.ends_with(".js") || rel.ends_with(".mjs") || rel.ends_with(".cjs") {
            Some(check_node_file(workspace, rel))
        } else if rel.ends_with(".py") {
            Some(check_python_file(workspace, rel))
        } else if rel.ends_with(".html") || rel.ends_with(".htm") {
            Some(check_html_refs(workspace, rel))
        } else if rel.ends_with(".jsx") || rel.ends_with(".tsx") || rel.ends_with(".ts") {
            Some(check_brace_balance_file(workspace, rel))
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

    if checked > 0 {
        tools.push("syntax");
    }

    if items.is_empty() && has_runnable_npm_build(workspace) {
        let build = check_npm_build(workspace);
        tools.push("npm-build");
        if !build.ok {
            items.extend(build.items);
        }
    }

    if tools.is_empty() {
        return DiagnosticsReport {
            tool: "none".into(),
            ok: true,
            items: Vec::new(),
            raw_summary: "No checkable JS/JSX/TS/JSON/HTML/Python/Rust files detected.".into(),
        };
    }
    let tool = if tools.len() == 1 && tools[0] == "syntax" {
        "auto-syntax-check".to_string()
    } else {
        tools.join("+")
    };
    let ok = items.is_empty();
    let summary = if ok {
        format!("Validation ({tool}) passed on {checked} file(s).")
    } else {
        format!("Found {} error(s) across {checked} file(s).", items.len())
    };
    DiagnosticsReport {
        tool,
        ok,
        items,
        raw_summary: summary,
    }
}

fn has_runnable_npm_build(workspace: &Path) -> bool {
    let pkg_path = workspace.join("package.json");
    if !pkg_path.is_file() || !workspace.join("node_modules").is_dir() {
        return false;
    }
    let Ok(raw) = fs::read_to_string(pkg_path) else {
        return false;
    };
    let Ok(val) = serde_json::from_str::<Value>(&raw) else {
        return false;
    };
    val["scripts"]["build"]
        .as_str()
        .is_some_and(|s| !s.trim().is_empty() && !s.contains("--watch"))
}

fn check_npm_build(workspace: &Path) -> DiagnosticsReport {
    let mut cmd = Command::new("npm");
    cmd.args(["run", "build", "--silent"])
        .current_dir(workspace)
        .env("CI", "1");
    let out = match run_command_with_timeout(cmd, BUILD_TIMEOUT) {
        Ok(out) => out,
        Err(err) => {
            let timed_out = err.contains("timed out");
            return DiagnosticsReport {
                tool: "npm run build".into(),
                ok: !timed_out,
                items: if timed_out {
                    vec![DiagnosticItem {
                        file: "package.json".into(),
                        line: 1,
                        column: 1,
                        severity: "error".into(),
                        message: err.clone(),
                    }]
                } else {
                    Vec::new()
                },
                raw_summary: err,
            };
        }
    };
    if out.status.success() {
        return DiagnosticsReport {
            tool: "npm run build".into(),
            ok: true,
            items: Vec::new(),
            raw_summary: "npm run build passed.".into(),
        };
    }
    let combined = format!(
        "{}\n{}",
        String::from_utf8_lossy(&out.stderr),
        String::from_utf8_lossy(&out.stdout)
    );
    let mut items = Vec::new();
    for line in combined.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(item) = parse_colon_diagnostic(trimmed) {
            items.push(item);
        }
        if items.len() >= 20 {
            break;
        }
    }
    if items.is_empty() {
        let snippet: String = combined.trim().chars().take(600).collect();
        items.push(DiagnosticItem {
            file: "package.json".into(),
            line: 1,
            column: 1,
            severity: "error".into(),
            message: if snippet.is_empty() {
                "npm run build failed.".into()
            } else {
                snippet
            },
        });
    }
    DiagnosticsReport {
        tool: "npm run build".into(),
        ok: false,
        items,
        raw_summary: "npm run build failed.".into(),
    }
}

fn parse_colon_diagnostic(line: &str) -> Option<DiagnosticItem> {
    let clean = strip_ansi(line);
    let lower = clean.to_ascii_lowercase();
    let looks_like_err = lower.contains("error")
        || lower.contains("cannot find")
        || lower.contains("failed to resolve")
        || lower.contains("unexpected");
    if !looks_like_err {
        return None;
    }
    let parts: Vec<&str> = clean.splitn(4, ':').collect();
    if parts.len() >= 3
        && let Ok(ln) = parts[1].trim().parse::<usize>()
    {
        let (col, msg): (usize, String) = if parts.len() == 4
            && let Ok(c) = parts[2].trim().parse::<usize>()
        {
            (c, parts[3].trim().to_string())
        } else {
            (1, parts[2..].join(":").trim().to_string())
        };
        let file = parts[0].trim();
        if !file.is_empty() && !file.contains(' ') {
            return Some(DiagnosticItem {
                file: file.into(),
                line: ln,
                column: col,
                severity: "error".into(),
                message: msg,
            });
        }
    }
    None
}

fn strip_ansi(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' && chars.peek() == Some(&'[') {
            chars.next();
            for next in chars.by_ref() {
                if next.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn check_json_file(workspace: &Path, rel: &str) -> DiagnosticsReport {
    let Ok(raw) = fs::read_to_string(workspace.join(rel)) else {
        return DiagnosticsReport {
            tool: "json".into(),
            ok: true,
            items: Vec::new(),
            raw_summary: format!("{rel} skipped."),
        };
    };
    match serde_json::from_str::<Value>(&raw) {
        Ok(_) => DiagnosticsReport {
            tool: "json".into(),
            ok: true,
            items: Vec::new(),
            raw_summary: format!("{rel} JSON OK."),
        },
        Err(err) => {
            let msg = err.to_string();
            DiagnosticsReport {
                tool: "json".into(),
                ok: false,
                items: vec![DiagnosticItem {
                    file: rel.into(),
                    line: err.line().max(1),
                    column: err.column().max(1),
                    severity: "error".into(),
                    message: format!("Invalid JSON: {msg}"),
                }],
                raw_summary: msg,
            }
        }
    }
}

fn check_html_refs(workspace: &Path, rel: &str) -> DiagnosticsReport {
    let html_path = workspace.join(rel);
    let Ok(raw) = fs::read_to_string(&html_path) else {
        return DiagnosticsReport {
            tool: "html".into(),
            ok: true,
            items: Vec::new(),
            raw_summary: format!("{rel} skipped."),
        };
    };
    let parent = html_path.parent().unwrap_or(workspace);
    let mut items = Vec::new();
    for (idx, line) in raw.lines().enumerate() {
        let lower = line.to_ascii_lowercase();
        let attrs = if lower.contains("<script") {
            Some("src")
        } else if lower.contains("<link") {
            Some("href")
        } else {
            None
        };
        let Some(attr) = attrs else { continue };
        for href in extract_attr_values(line, attr) {
            let trimmed = href.trim();
            if trimmed.is_empty()
                || trimmed.starts_with("http://")
                || trimmed.starts_with("https://")
                || trimmed.starts_with("//")
                || trimmed.starts_with("data:")
                || trimmed.starts_with('#')
                || trimmed.starts_with("mailto:")
            {
                continue;
            }
            let clean = trimmed
                .split(['?', '#'])
                .next()
                .unwrap_or_default()
                .trim();
            if clean.is_empty() {
                continue;
            }
            let candidate = if let Some(abs_rel) = clean.strip_prefix('/') {
                workspace.join(abs_rel)
            } else {
                parent.join(clean)
            };
            if !candidate.exists() {
                items.push(DiagnosticItem {
                    file: rel.into(),
                    line: idx + 1,
                    column: 1,
                    severity: "error".into(),
                    message: format!("Missing local asset referenced in HTML: {clean}"),
                });
            }
        }
    }
    let ok = items.is_empty();
    DiagnosticsReport {
        tool: "html-refs".into(),
        ok,
        items,
        raw_summary: if ok {
            format!("{rel} HTML asset references OK.")
        } else {
            format!("{rel} has missing local asset reference(s).")
        },
    }
}

fn extract_attr_values(line: &str, attr: &str) -> Vec<String> {
    let lower = line.to_ascii_lowercase();
    let needle = format!("{attr}=");
    let mut out = Vec::new();
    let mut pos = 0;
    while let Some(found) = lower[pos..].find(&needle) {
        let val_start = pos + found + needle.len();
        let rest = &line[val_start..];
        let mut chars = rest.chars();
        let Some(quote @ ('"' | '\'')) = chars.next() else {
            pos = val_start;
            continue;
        };
        let inner = &rest[1..];
        if let Some(end) = inner.find(quote) {
            out.push(inner[..end].to_string());
            pos = val_start + 1 + end + 1;
        } else {
            break;
        }
    }
    out
}

fn check_brace_balance_file(workspace: &Path, rel: &str) -> DiagnosticsReport {
    let Ok(raw) = fs::read_to_string(workspace.join(rel)) else {
        return DiagnosticsReport {
            tool: "syntax".into(),
            ok: true,
            items: Vec::new(),
            raw_summary: format!("{rel} skipped."),
        };
    };
    let mut stack: Vec<(char, usize, usize)> = Vec::new();
    let mut items = Vec::new();
    let mut chars = raw.chars().peekable();
    let (mut line, mut col) = (1usize, 0usize);
    let mut in_single = false;
    let mut in_double = false;
    let mut in_template = false;
    let mut in_line_cmt = false;
    let mut in_block_cmt = false;
    let mut escaped = false;

    while let Some(c) = chars.next() {
        if c == '\n' {
            line += 1;
            col = 0;
            in_line_cmt = false;
            in_single = false;
            in_double = false;
            escaped = false;
            continue;
        }
        col += 1;
        if in_line_cmt {
            continue;
        }
        if in_block_cmt {
            if c == '*' && chars.peek() == Some(&'/') {
                chars.next();
                col += 1;
                in_block_cmt = false;
            }
            continue;
        }
        if in_single || in_double || in_template {
            if escaped {
                escaped = false;
                continue;
            }
            if c == '\\' {
                escaped = true;
            } else if in_single && c == '\'' {
                in_single = false;
            } else if in_double && c == '"' {
                in_double = false;
            } else if in_template && c == '`' {
                in_template = false;
            }
            continue;
        }
        match c {
            '/' if chars.peek() == Some(&'/') => {
                chars.next();
                col += 1;
                in_line_cmt = true;
            }
            '/' if chars.peek() == Some(&'*') => {
                chars.next();
                col += 1;
                in_block_cmt = true;
            }
            '\'' => in_single = true,
            '"' => in_double = true,
            '`' => in_template = true,
            '(' | '[' | '{' => stack.push((c, line, col)),
            ')' | ']' | '}' => {
                let expected = match c {
                    ')' => '(',
                    ']' => '[',
                    _ => '{',
                };
                match stack.pop() {
                    Some((open, _, _)) if open == expected => {}
                    Some((open, o_ln, o_col)) => {
                        items.push(DiagnosticItem {
                            file: rel.into(),
                            line,
                            column: col,
                            severity: "error".into(),
                            message: format!(
                                "Mismatched '{c}' (expected closing for '{open}' opened at {o_ln}:{o_col})."
                            ),
                        });
                        break;
                    }
                    None => {
                        items.push(DiagnosticItem {
                            file: rel.into(),
                            line,
                            column: col,
                            severity: "error".into(),
                            message: format!("Unexpected closing '{c}'."),
                        });
                        break;
                    }
                }
            }
            _ => {}
        }
    }
    if items.is_empty()
        && let Some((open, o_ln, o_col)) = stack.pop()
    {
        items.push(DiagnosticItem {
            file: rel.into(),
            line: o_ln,
            column: o_col,
            severity: "error".into(),
            message: format!("Unclosed '{open}'."),
        });
    }
    let ok = items.is_empty();
    DiagnosticsReport {
        tool: "syntax-balance".into(),
        ok,
        items,
        raw_summary: if ok {
            format!("{rel} bracket syntax OK.")
        } else {
            format!("{rel} has unmatched brackets/braces.")
        },
    }
}

fn check_cargo(workspace: &Path) -> DiagnosticsReport {
    let mut cmd = Command::new("cargo");
    cmd.args(["check", "--message-format=json", "--quiet"])
        .current_dir(workspace)
        .env("CARGO_BUILD_JOBS", "2");
    let out = match run_command_with_timeout(cmd, CARGO_TIMEOUT) {
        Ok(out) => out,
        Err(err) => {
            return DiagnosticsReport {
                tool: "cargo check".into(),
                ok: false,
                items: vec![DiagnosticItem {
                    file: "Cargo.toml".into(),
                    line: 1,
                    column: 1,
                    severity: "error".into(),
                    message: err.clone(),
                }],
                raw_summary: err,
            };
        }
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
    let mut cmd = Command::new("npx");
    cmd.args(["--no-install", "tsc", "--noEmit", "--pretty", "false"])
        .current_dir(workspace);
    let out = match run_command_with_timeout(cmd, BUILD_TIMEOUT) {
        Ok(out) => out,
        Err(err) => {
            return DiagnosticsReport {
                tool: "tsc --noEmit".into(),
                ok: false,
                items: vec![DiagnosticItem {
                    file: "tsconfig.json".into(),
                    line: 1,
                    column: 1,
                    severity: "error".into(),
                    message: err.clone(),
                }],
                raw_summary: err,
            };
        }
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
    let (line_no, col_no) = parse_node_location(&stderr);
    let items = vec![DiagnosticItem { file: rel.into(), line: line_no, column: col_no, severity: "error".into(), message: stderr.clone() }];
    DiagnosticsReport { tool: "node --check".into(), ok: false, items, raw_summary: stderr }
}

fn parse_node_location(stderr: &str) -> (usize, usize) {
    let Some(first) = stderr.lines().next() else {
        return (1, 1);
    };
    let mut parts = first.rsplit(':');
    let a = parts.next().and_then(|s| s.trim().parse::<usize>().ok());
    let b = parts.next().and_then(|s| s.trim().parse::<usize>().ok());
    match (b, a) {
        (Some(line), Some(col)) => (line.max(1), col.max(1)),
        (None, Some(line)) => (line.max(1), 1),
        _ => (1, 1),
    }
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
    let line_no = stderr
        .lines()
        .find_map(|l| {
            let idx = l.find("line ")?;
            l[idx + 5..].split(|c: char| !c.is_ascii_digit()).next()?.parse::<usize>().ok()
        })
        .unwrap_or(1);
    let items = vec![DiagnosticItem { file: rel.into(), line: line_no, column: 1, severity: "error".into(), message: stderr.clone() }];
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
    if let Some(start) = trimmed.find("```") {
        let after_open = &trimmed[start + 3..];
        let body_start = after_open.find('\n').map(|i| i + 1).unwrap_or(0);
        let body = &after_open[body_start..];
        if let Some(end) = body.rfind("```") {
            return body[..end].trim_matches('\n').to_string();
        }
        return body.trim_matches('\n').to_string();
    }
    trimmed.to_string()
}
