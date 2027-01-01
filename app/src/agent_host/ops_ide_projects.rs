use std::path::PathBuf;

use agentic_core::ide::{
    ProjectStore, create_folder_exclusive, create_project_on_disk, git_commit_all, git_file_diff,
    git_status_summary, search_in_workspace,
};
use agentic_core::settings::{AppPaths, load_settings, save_settings};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::ops_ide::{checked_workspace, resolve_workspace};
use crate::agent_host::panel_ui::emit;
use crate::state::AppState;

pub fn project_store(paths: &AppPaths) -> ProjectStore {
    ProjectStore::at(paths.data_dir.join("projects.json"))
}

pub fn default_projects_root(paths: &AppPaths) -> PathBuf {
    let dir = paths.data_dir.join("projects");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    match op {
        "ideProjectsList" => emit_projects(app, None, None),
        "ideCreateProject" => create_project(app, payload),
        "ideOpenProject" => open_project(app, payload),
        "ideRemoveProject" => remove_project(app, payload),
        "ideSearch" => search(app, payload),
        "ideCreateFolder" => create_folder(app, payload),
        "ideGitStatus" => git_status(app, payload),
        "ideGitDiff" => git_diff(app, payload),
        "ideGitCommit" => git_commit(app, payload),
        _ => return false,
    }
    true
}

pub fn emit_projects(app: &AppHandle, notice: Option<String>, error: Option<String>) {
    let paths = &app.state::<AppState>().paths;
    let store = project_store(paths);
    let active = resolve_workspace(paths).to_string_lossy().into_owned();
    let root = default_projects_root(paths).to_string_lossy().into_owned();
    emit(app, "ideProjectsRender", json!({
        "projects": store.list(),
        "activeWorkspace": active,
        "defaultRoot": root,
        "notice": notice,
        "error": error,
    }));
}

fn create_project(app: &AppHandle, payload: &Value) {
    let name = payload["name"].as_str().unwrap_or_default().trim();
    let template = payload["template"].as_str().unwrap_or("blank");
    let raw_parent = payload["parentDir"].as_str().unwrap_or_default().trim();
    let paths = app.state::<AppState>().paths.clone();
    let parent = if raw_parent.is_empty() {
        default_projects_root(&paths)
    } else {
        PathBuf::from(raw_parent)
    };
    match create_project_on_disk(&parent, name, template) {
        Ok((dir, tpl)) => {
            let store = project_store(&paths);
            let _ = store.upsert(name, &dir, tpl.id());
            let mut settings = load_settings(&paths);
            settings.ide_workspace_dir = dir.to_string_lossy().into_owned();
            let _ = save_settings(&paths, &settings);
            let notice = format!("Created project '{name}' ({})", tpl.id());
            emit_projects(app, Some(notice.clone()), None);
            super::ops_ide::handle(app, "idePage", &json!({}));
            emit(app, "ideProjectOpened", json!({
                "workspace": settings.ide_workspace_dir,
                "entryFile": tpl.starter_entry(),
                "name": name,
                "fullIde": payload["openFullIde"].as_bool().unwrap_or(true),
            }));
        }
        Err(err) => emit_projects(app, None, Some(err)),
    }
}

fn open_project(app: &AppHandle, payload: &Value) {
    let raw_path = payload["path"].as_str().unwrap_or_default().trim();
    let name = payload["name"].as_str().unwrap_or_default();
    let dir = PathBuf::from(raw_path);
    if raw_path.is_empty() || !dir.is_dir() {
        return emit_projects(app, None, Some(format!("Directory does not exist: {raw_path}")));
    }
    let paths = app.state::<AppState>().paths.clone();
    let store = project_store(&paths);
    let _ = store.upsert(name, &dir, payload["template"].as_str().unwrap_or("blank"));
    let mut settings = load_settings(&paths);
    settings.ide_workspace_dir = dir.to_string_lossy().into_owned();
    let _ = save_settings(&paths, &settings);
    emit_projects(app, Some(format!("Opened project: {}", settings.ide_workspace_dir)), None);
    super::ops_ide::handle(app, "idePage", &json!({}));
    emit(app, "ideProjectOpened", json!({
        "workspace": settings.ide_workspace_dir,
        "name": name,
        "fullIde": payload["openFullIde"].as_bool().unwrap_or(false),
    }));
}

fn remove_project(app: &AppHandle, payload: &Value) {
    let id = payload["id"].as_str().unwrap_or_default();
    let paths = &app.state::<AppState>().paths;
    match project_store(paths).remove(id) {
        Ok(true) => emit_projects(app, Some("Project removed from list (files kept on disk).".into()), None),
        Ok(false) => emit_projects(app, None, Some("Project not found.".into())),
        Err(err) => emit_projects(app, None, Some(err)),
    }
}

fn search(app: &AppHandle, payload: &Value) {
    let query = payload["query"].as_str().unwrap_or_default().to_string();
    let Some(ws) = checked_workspace(app, payload) else { return };
    let workspace = ws.clone();
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let hits = tokio::task::spawn_blocking(move || search_in_workspace(&ws, &query, 100))
            .await
            .unwrap_or_default();
        emit(&app, "ideSearchResult", json!({ "workspace": workspace, "hits": hits }));
    });
}

fn create_folder(app: &AppHandle, payload: &Value) {
    let Some(ws) = checked_workspace(app, payload) else { return };
    let rel = payload["path"].as_str().unwrap_or_default().trim();
    match create_folder_exclusive(&ws, rel) {
        Ok(()) => {
            super::ops_ide::handle(app, "idePage", &json!({}));
        }
        Err(err) => emit(app, "ideFileSaved", json!({ "ok": false, "workspace": ws, "path": rel, "error": err })),
    }
}

fn git_status(app: &AppHandle, payload: &Value) {
    let Some(ws) = checked_workspace(app, payload) else { return };
    let workspace = ws.clone();
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let status = tokio::task::spawn_blocking(move || git_status_summary(&ws))
            .await
            .ok();
        emit(&app, "ideGitStatusResult", json!({ "workspace": workspace, "status": status }));
    });
}

fn git_diff(app: &AppHandle, payload: &Value) {
    let Some(ws) = checked_workspace(app, payload) else { return };
    let rel = payload["path"].as_str().unwrap_or_default().to_string();
    let workspace = ws.clone();
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let rel_clone = rel.clone();
        let res = tokio::task::spawn_blocking(move || git_file_diff(&ws, &rel_clone))
            .await
            .unwrap_or_else(|e| Err(e.to_string()));
        match res {
            Ok(diff) => emit(&app, "ideGitDiffResult", json!({ "workspace": workspace, "path": rel, "ok": true, "diff": diff })),
            Err(err) => emit(&app, "ideGitDiffResult", json!({ "workspace": workspace, "path": rel, "ok": false, "error": err })),
        }
    });
}

fn git_commit(app: &AppHandle, payload: &Value) {
    let Some(ws) = checked_workspace(app, payload) else { return };
    let message = payload["message"].as_str().unwrap_or_default().to_string();
    let workspace = ws.clone();
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let res = tokio::task::spawn_blocking(move || {
            let out = git_commit_all(&ws, &message)?;
            let status = git_status_summary(&ws);
            Ok::<_, String>((out, status))
        })
        .await
        .unwrap_or_else(|e| Err(e.to_string()));
        match res {
            Ok((out, status)) => {
                emit(&app, "ideGitCommitResult", json!({ "workspace": workspace, "ok": true, "message": out }));
                emit(&app, "ideGitStatusResult", json!({ "workspace": workspace, "status": status }));
            }
            Err(err) => emit(&app, "ideGitCommitResult", json!({ "workspace": workspace, "ok": false, "error": err })),
        }
    });
}
