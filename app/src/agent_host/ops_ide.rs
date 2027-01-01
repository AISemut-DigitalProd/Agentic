use std::path::PathBuf;

use agentic_core::checkpoint::{CliGit, ShadowCheckpoints};
use agentic_core::ide::{compute_line_diff, list_tree, read_file_text, safe_resolve, write_file_text};
use agentic_core::settings::{AppPaths, load_settings, save_settings};
use agentic_linux::sandbox::{Availability, SandboxSpec, configured_mode, resolve_mode, run_sandboxed};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use crate::agent_host::panel_ui::emit;
use crate::state::AppState;

const IDE_RUN_ID: &str = "ide-studio";
const TREE_LIMIT: usize = 350;
const TERMINAL_TIMEOUT_SECS: u64 = 45;

pub fn resolve_workspace(paths: &AppPaths) -> PathBuf {
    let settings = load_settings(paths);
    let configured = settings.ide_workspace_dir.trim();
    if !configured.is_empty() {
        let p = PathBuf::from(configured);
        if p.is_dir() {
            return p;
        }
    }
    let cwd = std::env::current_dir().unwrap_or_else(|_| paths.workspace_dir());
    if cwd.is_dir() && cwd.join("Cargo.toml").exists() {
        return cwd;
    }
    let ws = paths.workspace_dir();
    let _ = std::fs::create_dir_all(&ws);
    ws
}

fn ide_shadow(paths: &AppPaths, workspace: &PathBuf) -> ShadowCheckpoints {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut hash = DefaultHasher::new();
    workspace.hash(&mut hash);
    let dir = paths.shadow_dir().join("ide").join(format!("{:016x}", hash.finish()));
    ShadowCheckpoints::new(dir, workspace.clone(), Box::new(CliGit))
}

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    match op {
        "idePage" => emit_page(app, None, None),
        "ideSetWorkspace" => set_workspace(app, payload),
        "ideReadFile" => read_file(app, payload),
        "ideSaveFile" => save_file(app, payload),
        "ideRollback" => rollback(app, payload),
        "ideDiff" => diff_text(app, payload),
        "ideTerminal" => run_terminal(app, payload),
        _ => return false,
    }
    true
}

fn emit_page(app: &AppHandle, notice: Option<String>, error: Option<String>) {
    let paths = app.state::<AppState>().paths.clone();
    let workspace = resolve_workspace(&paths);
    let ws_str = workspace.to_string_lossy().into_owned();
    let tree = list_tree(&workspace, TREE_LIMIT);
    let shadow = ide_shadow(&paths, &workspace);
    let checkpoints: Vec<Value> = shadow
        .checkpointed_steps(IDE_RUN_ID)
        .into_iter()
        .rev()
        .take(15)
        .map(|c| {
            let files: Vec<String> = c.files.iter().map(|f| f.path.to_string_lossy().into_owned()).collect();
            json!({ "step": c.step, "files": files })
        })
        .collect();
    let settings = load_settings(&paths);
    let fast_model = if !settings.auxiliary_model.trim().is_empty() {
        settings.auxiliary_model.clone()
    } else {
        settings.models.first().map(|m| m.display_label().to_string()).unwrap_or_else(|| "Unconfigured".into())
    };
    emit(app, "ideRender", json!({
        "workspace": ws_str,
        "tree": tree,
        "checkpoints": checkpoints,
        "fastModel": fast_model,
        "notice": notice,
        "error": error,
    }));
}

fn set_workspace(app: &AppHandle, payload: &Value) {
    let raw = payload["path"].as_str().unwrap_or_default().trim();
    let path = PathBuf::from(raw);
    if raw.is_empty() || !path.is_dir() {
        return emit_page(app, None, Some(format!("Directory does not exist: {raw}")));
    }
    let paths = &app.state::<AppState>().paths;
    let mut settings = load_settings(paths);
    settings.ide_workspace_dir = path.to_string_lossy().into_owned();
    let _ = save_settings(paths, &settings);
    emit_page(app, Some(format!("Opened workspace: {}", settings.ide_workspace_dir)), None);
}

pub(super) fn checked_workspace(app: &AppHandle, payload: &Value) -> Option<PathBuf> {
    let ws = resolve_workspace(&app.state::<AppState>().paths);
    if payload["workspace"].as_str() == ws.to_str() && ws.to_str().is_some() {
        return Some(ws);
    }
    emit(app, "ideFileSaved", json!({
        "ok": false, "workspace": payload["workspace"], "path": payload["path"],
        "requestId": payload["requestId"], "error": "Workspace changed. Reopen the project and retry."
    }));
    None
}

fn read_file(app: &AppHandle, payload: &Value) {
    let rel = payload["path"].as_str().unwrap_or_default();
    let Some(ws) = checked_workspace(app, payload) else { return };
    let body = match read_file_text(&ws, rel) {
        Ok(file) => json!({ "ok": true, "workspace": ws, "file": file }),
        Err(err) => json!({ "ok": false, "workspace": ws, "path": rel, "error": err }),
    };
    emit(app, "ideFileLoaded", body);
}

fn save_file(app: &AppHandle, payload: &Value) {
    let Some(ws) = checked_workspace(app, payload) else { return };
    let rel = payload["path"].as_str().unwrap_or_default();
    let paths = app.state::<AppState>().paths.clone();
    let result = (|| -> Result<_, String> {
        let content = payload["content"].as_str().ok_or("Missing file content.")?;
        let current = read_file_text(&ws, rel)?;
        if payload["original"].as_str() != Some(&current.content) {
            return Err("File changed on disk. Copy your draft and reopen the file before saving.".into());
        }
        let full = safe_resolve(&ws, rel)?;
        let shadow = ide_shadow(&paths, &ws);
        let step = shadow.next_checkpoint_step(IDE_RUN_ID);
        shadow.checkpoint_before_step(IDE_RUN_ID, step, &[full]).map_err(|e| e.to_string())?;
        write_file_text(&ws, rel, content)?;
        Ok(step)
    })();
    emit(app, "ideFileSaved", json!({
        "ok": result.is_ok(), "workspace": ws, "requestId": payload["requestId"],
        "path": rel, "error": result.as_ref().err()
    }));
    if let Ok(step) = result {
        emit_page(app, Some(format!("Saved {rel} (Shadow checkpoint #{step})")), None);
    }
}

fn rollback(app: &AppHandle, payload: &Value) {
    let step = payload["step"].as_u64().unwrap_or(0) as u32;
    let paths = app.state::<AppState>().paths.clone();
    let Some(ws) = checked_workspace(app, payload) else { return };
    let shadow = ide_shadow(&paths, &ws);
    let target = if step > 0 { step } else { shadow.checkpointed_steps(IDE_RUN_ID).last().map_or(0, |c| c.step) };
    if target == 0 {
        return emit_page(app, None, Some("No Shadow Rollback checkpoints yet.".into()));
    }
    match shadow.rollback_to_step(IDE_RUN_ID, target) {
        Ok(report) => {
            let count = report.restored.len() + report.removed.len();
            emit(app, "ideRolledBack", json!({ "ok": true, "workspace": ws, "step": target, "restored": report.restored }));
            emit_page(app, Some(format!("Shadow rolled back to step #{target} ({count} file(s)).")), None);
        }
        Err(err) => emit_page(app, None, Some(format!("Rollback failed: {err}"))),
    }
}

fn diff_text(app: &AppHandle, payload: &Value) {
    let original = payload["original"].as_str().unwrap_or_default();
    let proposed = payload["proposed"].as_str().unwrap_or_default();
    let path = payload["path"].as_str().unwrap_or_default();
    let title = payload["title"].as_str().unwrap_or("Diff Preview");
    let diff = compute_line_diff(original, proposed);
    emit(app, "ideProposal", json!({
        "ok": true, "workspace": payload["workspace"], "path": path, "title": title,
        "original": original, "proposed": proposed, "diff": diff,
    }));
}

fn run_terminal(app: &AppHandle, payload: &Value) {
    let cmd = payload["command"].as_str().unwrap_or_default().trim().to_string();
    if cmd.is_empty() {
        return;
    }
    let paths = app.state::<AppState>().paths.clone();
    let Some(ws) = checked_workspace(app, payload) else { return };
    let workspace = ws.clone();
    let settings = load_settings(&paths);
    let requested = configured_mode(&settings.python_mode);
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let res = tokio::task::spawn_blocking(move || {
            let mode = resolve_mode(&requested, Availability::probe())?;
            let spec = SandboxSpec::new(vec!["/bin/sh".into(), "-c".into(), cmd.clone()], ws, TERMINAL_TIMEOUT_SECS);
            let out = run_sandboxed(mode, &spec);
            Ok::<_, String>(json!({
                "ok": out.success(), "command": cmd, "exitCode": out.exit_code,
                "timedOut": out.timed_out, "stdout": out.stdout, "stderr": out.stderr,
            }))
        })
        .await
        .unwrap_or_else(|e| Err(e.to_string()));
        let mut body = match res {
            Ok(val) => val,
            Err(err) => json!({ "ok": false, "stderr": err }),
        };
        body["workspace"] = json!(workspace);
        emit(&app, "ideTerminalResult", body);
    });
}
