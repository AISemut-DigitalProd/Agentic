use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use agentic_core::agent::ActionOutcome;
use agentic_core::settings::load_settings;
use serde_json::Value;
use tauri::Manager;

use crate::agent_host::PageExecutor;
use crate::state::AppState;

const DEFAULT_RADIUS: usize = 35;
const MAX_RADIUS: usize = 120;

fn resolve_path(executor: &PageExecutor, raw: &str) -> Result<PathBuf, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("path is required.".into());
    }
    let candidate = Path::new(trimmed);
    if candidate.is_absolute() {
        return Ok(candidate.to_path_buf());
    }
    let ws = executor.app.state::<AppState>().paths.workspace_dir();
    Ok(ws.join(candidate))
}

pub fn editor_open(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let path = match resolve_path(executor, action["path"].as_str().unwrap_or_default()) {
        Ok(p) => p,
        Err(e) => return ActionOutcome::Continue { observation: format!("editor_open: {e}") },
    };
    if !path.exists() {
        return ActionOutcome::Continue {
            observation: format!("editor_open: file not found: {}", path.display()),
        };
    }
    let line = action["line"].as_u64().unwrap_or(1).max(1);
    let col = action["col"].as_u64().unwrap_or(1).max(1);
    let settings = load_settings(&executor.app.state::<AppState>().paths);
    let editor = action["editor"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| settings.editor_command.trim());
    let target = format!("{}:{line}:{col}", path.display());
    let cli = if editor.is_empty() { "code" } else { editor };
    let launched = Command::new(cli)
        .args(["-g", &target])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    let observation = match launched {
        Ok(_) => format!("editor_open: opened {target} in {cli}"),
        Err(_) => match Command::new("/usr/bin/open")
            .arg(&path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(_) => format!("editor_open: '{cli}' CLI not found; opened {} with macOS default app", path.display()),
            Err(e) => format!("editor_open: failed to open {}: {e}", path.display()),
        },
    };
    executor.log(&observation);
    ActionOutcome::Continue { observation }
}

pub fn editor_context(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let path = match resolve_path(executor, action["path"].as_str().unwrap_or_default()) {
        Ok(p) => p,
        Err(e) => return ActionOutcome::Continue { observation: format!("editor_context: {e}") },
    };
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) => {
            return ActionOutcome::Continue {
                observation: format!("editor_context: failed to read {}: {e}", path.display()),
            };
        }
    };
    let lines: Vec<&str> = text.lines().collect();
    let total = lines.len();
    let center = action["line"].as_u64().unwrap_or(1).max(1) as usize;
    let radius = (action["radius"].as_u64().unwrap_or(DEFAULT_RADIUS as u64) as usize).min(MAX_RADIUS);
    let start = center.saturating_sub(radius).max(1);
    let end = (center + radius).min(total);
    let mut out = vec![format!("File: {} (lines {start}-{end} of {total})", path.display())];
    for idx in start..=end {
        if let Some(line) = lines.get(idx - 1) {
            out.push(format!("{idx:>5} | {line}"));
        }
    }
    ActionOutcome::Continue { observation: out.join("\n") }
}

pub fn editor_patch(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let path = match resolve_path(executor, action["path"].as_str().unwrap_or_default()) {
        Ok(p) => p,
        Err(e) => return ActionOutcome::Continue { observation: format!("editor_patch: {e}") },
    };
    let target = action["target"].as_str().unwrap_or_default();
    let replacement = action["replacement"].as_str().unwrap_or_default();
    if target.is_empty() {
        return ActionOutcome::Continue {
            observation: "editor_patch: target text must not be empty.".into(),
        };
    }
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) => {
            return ActionOutcome::Continue {
                observation: format!("editor_patch: failed to read {}: {e}", path.display()),
            };
        }
    };
    let count = text.matches(target).count();
    if count == 0 {
        return ActionOutcome::Continue {
            observation: format!("editor_patch: target snippet not found in {}.", path.display()),
        };
    }
    let updated = text.replacen(target, replacement, 1);
    if let Err(e) = std::fs::write(&path, updated) {
        return ActionOutcome::Continue {
            observation: format!("editor_patch: failed to write {}: {e}", path.display()),
        };
    }
    let msg = format!("editor_patch: patched {} (1 of {count} match(es))", path.display());
    executor.log(&msg);
    ActionOutcome::Continue { observation: msg }
}
