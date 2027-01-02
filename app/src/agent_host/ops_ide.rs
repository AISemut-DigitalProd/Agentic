use std::path::PathBuf;

use agentic_core::checkpoint::{CliGit, ShadowCheckpoints};
use agentic_core::ide::{
    compute_line_diff, git_status_summary, list_tree, read_file_text, safe_resolve, write_file_text,
};
use agentic_core::settings::{AppPaths, load_settings, save_settings};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use crate::agent_host::AgentHost;
use crate::agent_host::panel_ui::emit;
use crate::state::AppState;

const IDE_RUN_ID: &str = "ide-studio";
const TREE_LIMIT: usize = 350;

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

pub(super) fn sync_runtime_workspace(app: &AppHandle, dir: &PathBuf) {
    if let Some(host) = app.try_state::<AgentHost>()
        && let Some(rt) = host.runtime().as_mut()
    {
        rt.set_workspace_dir(dir.clone());
    }
}

pub(super) fn ide_shadow(paths: &AppPaths, workspace: &PathBuf) -> ShadowCheckpoints {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut hash = DefaultHasher::new();
    workspace.hash(&mut hash);
    let dir = paths.shadow_dir().join("ide").join(format!("{:016x}", hash.finish()));
    ShadowCheckpoints::new(dir, workspace.clone(), Box::new(CliGit))
}

pub(crate) fn record_ide_checkpoint(
    paths: &AppPaths,
    workspace: &PathBuf,
    target_paths: &[PathBuf],
) -> Option<u32> {
    if target_paths.is_empty() {
        return None;
    }
    let shadow = ide_shadow(paths, workspace);
    let step = shadow.next_checkpoint_step(IDE_RUN_ID);
    shadow
        .checkpoint_before_step(IDE_RUN_ID, step, target_paths)
        .ok()
        .map(|_| step)
}

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    match op {
        "idePage" => emit_page(app, None, None),
        "ideSetWorkspace" => set_workspace(app, payload),
        "ideReadFile" => read_file(app, payload),
        "ideSaveFile" => save_file(app, payload),
        "ideRollback" => rollback(app, payload),
        "ideDiff" => diff_text(app, payload),
        _ => return false,
    }
    true
}

pub(crate) fn emit_page(app: &AppHandle, notice: Option<String>, error: Option<String>) {
    let paths = app.state::<AppState>().paths.clone();
    let workspace = resolve_workspace(&paths);
    let ws_str = workspace.to_string_lossy().into_owned();
    let tree = list_tree(&workspace, TREE_LIMIT);
    let shadow = ide_shadow(&paths, &workspace);
    let checkpoints: Vec<Value> = shadow
        .checkpointed_steps(IDE_RUN_ID)
        .into_iter()
        .rev()
        .take(30)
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
    let projects = super::ops_ide_projects::project_store(&paths).list();
    let default_root = super::ops_ide_projects::default_projects_root(&paths).to_string_lossy().into_owned();
    let git_status = git_status_summary(&workspace);
    let term_cwd = super::ops_ide_terminal::current_cwd(&workspace).to_string_lossy().into_owned();
    emit(app, "ideRender", json!({
        "workspace": ws_str,
        "tree": tree,
        "checkpoints": checkpoints,
        "fastModel": fast_model,
        "projects": projects,
        "defaultRoot": default_root,
        "gitBranch": git_status.branch,
        "gitIsRepo": git_status.is_repo,
        "gitChangedCount": git_status.files.len(),
        "termCwd": term_cwd,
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
    sync_runtime_workspace(app, &path);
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
    let is_auto = payload["autoSave"].as_bool().unwrap_or(false);
    let paths = app.state::<AppState>().paths.clone();
    let result = (|| -> Result<Option<u32>, String> {
        let content = payload["content"].as_str().ok_or("Missing file content.")?;
        let current = read_file_text(&ws, rel)?;
        if payload["original"].as_str() != Some(&current.content) {
            return Err("File changed on disk. Copy your draft and reopen the file before saving.".into());
        }
        let step = if !is_auto {
            let full = safe_resolve(&ws, rel)?;
            let shadow = ide_shadow(&paths, &ws);
            let s = shadow.next_checkpoint_step(IDE_RUN_ID);
            shadow.checkpoint_before_step(IDE_RUN_ID, s, &[full]).map_err(|e| e.to_string())?;
            Some(s)
        } else {
            None
        };
        write_file_text(&ws, rel, content)?;
        Ok(step)
    })();
    emit(app, "ideFileSaved", json!({
        "ok": result.is_ok(),
        "autoSave": is_auto,
        "workspace": ws,
        "requestId": payload["requestId"],
        "path": rel,
        "error": result.as_ref().err()
    }));
    if let Ok(Some(step)) = result {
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
            emit(app, "ideRolledBack", json!({
                "ok": true,
                "workspace": ws,
                "step": target,
                "restored": report.restored,
                "removed": report.removed,
            }));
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
