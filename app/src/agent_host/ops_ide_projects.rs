use std::path::PathBuf;

use agentic_core::ide::{
    ProjectStore, create_folder_exclusive, create_project_on_disk, git_commit_all,
    git_diff_summary_for_ai, git_discard_file, git_fetch, git_file_diff_mode, git_init_repo,
    git_pull, git_push, git_stage_all, git_stage_file, git_status_summary, git_unstage_all,
    git_unstage_file, safe_delete_project_dir, search_in_workspace,
};
use agentic_core::settings::{AppPaths, load_settings, save_settings};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::ops_ide::{checked_workspace, resolve_workspace, sync_runtime_workspace};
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
        "idePickFolder" => pick_folder(app, payload),
        "ideCreateProject" => create_project(app, payload),
        "ideOpenProject" => open_project(app, payload),
        "ideRemoveProject" => remove_project(app, payload),
        "ideDeleteProject" => delete_project(app, payload),
        "ideSearch" => search(app, payload),
        "ideCreateFolder" => create_folder(app, payload),
        "ideGitStatus" => git_status(app, payload),
        "ideGitInit" => git_init(app, payload),
        "ideGitStage" => git_stage(app, payload),
        "ideGitStageAll" => git_stage_all_op(app, payload),
        "ideGitUnstage" => git_unstage(app, payload),
        "ideGitUnstageAll" => git_unstage_all_op(app, payload),
        "ideGitDiscard" => git_discard(app, payload),
        "ideGitDiff" => git_diff(app, payload),
        "ideGitCommit" => git_commit(app, payload),
        "ideGitFetch" => git_remote_op(app, payload, "fetch"),
        "ideGitPull" => git_remote_op(app, payload, "pull"),
        "ideGitPush" => git_remote_op(app, payload, "push"),
        "ideGitGenMessage" => git_gen_message(app, payload),
        _ => return false,
    }
    true
}

fn pick_folder(app: &AppHandle, payload: &Value) {
    let target = payload["target"].as_str().unwrap_or("parent").to_string();
    let prompt = payload["prompt"]
        .as_str()
        .unwrap_or("Select project folder")
        .replace('"', "'");
    let open_after = payload["openAfter"].as_bool().unwrap_or(false);
    let open_full_ide = payload["openFullIde"].as_bool().unwrap_or(true);
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        #[cfg(target_os = "macos")]
        let result = std::process::Command::new("/usr/bin/osascript")
            .args([
                "-e",
                &format!("POSIX path of (choose folder with prompt \"{prompt}\")"),
            ])
            .output();
        #[cfg(not(target_os = "macos"))]
        let result: Result<std::process::Output, std::io::Error> = Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "Native folder picker is only supported on macOS.",
        ));
        match result {
            Ok(out) if out.status.success() => {
                let raw = String::from_utf8_lossy(&out.stdout).trim().to_string();
                let path = raw.trim_end_matches('/').to_string();
                let path = if path.is_empty() { "/".to_string() } else { path };
                emit(&app, "ideFolderPicked", json!({
                    "ok": true, "path": path, "target": target, "cancelled": false
                }));
                if open_after {
                    let name = std::path::Path::new(&path)
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("Project")
                        .to_string();
                    open_project(&app, &json!({
                        "path": path,
                        "name": name,
                        "openFullIde": open_full_ide,
                    }));
                }
            }
            Ok(out) => {
                let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
                let cancelled = err.contains("-128") || err.to_ascii_lowercase().contains("cancel");
                emit(&app, "ideFolderPicked", json!({
                    "ok": false, "target": target, "cancelled": cancelled,
                    "error": if cancelled { "" } else { err.as_str() }
                }));
            }
            Err(err) => {
                emit(&app, "ideFolderPicked", json!({
                    "ok": false, "target": target, "cancelled": false, "error": err.to_string()
                }));
            }
        }
    });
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
            sync_runtime_workspace(app, &dir);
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
    sync_runtime_workspace(app, &dir);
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

fn delete_project(app: &AppHandle, payload: &Value) {
    let id = payload["id"].as_str().unwrap_or_default();
    let delete_files = payload["deleteFiles"].as_bool().unwrap_or(false);
    let paths = app.state::<AppState>().paths.clone();
    let store = project_store(&paths);
    let Some(entry) = store.get(id) else {
        return emit_projects(app, None, Some("Project not found.".into()));
    };
    if delete_files {
        let home = std::env::var_os("HOME").map(PathBuf::from);
        if let Err(err) = safe_delete_project_dir(
            std::path::Path::new(&entry.path),
            home.as_deref(),
            Some(&paths.data_dir),
        ) {
            return emit_projects(app, None, Some(err));
        }
    }
    if let Err(err) = store.remove(id) {
        return emit_projects(app, None, Some(err));
    }
    let mut settings = load_settings(&paths);
    let was_active = settings.ide_workspace_dir == entry.path;
    if was_active {
        let next = store
            .list()
            .into_iter()
            .next()
            .map(|p| PathBuf::from(p.path))
            .filter(|p| p.is_dir())
            .unwrap_or_else(|| default_projects_root(&paths));
        settings.ide_workspace_dir = next.to_string_lossy().into_owned();
        let _ = save_settings(&paths, &settings);
        sync_runtime_workspace(app, &next);
    }
    let msg = if delete_files {
        format!("Deleted project '{}' and its folder.", entry.name)
    } else {
        format!("Removed '{}' from list (files kept on disk).", entry.name)
    };
    emit_projects(app, Some(msg.clone()), None);
    super::ops_ide::emit_page(app, Some(msg), None);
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

fn git_init(app: &AppHandle, payload: &Value) {
    let Some(ws) = checked_workspace(app, payload) else { return };
    let workspace = ws.clone();
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let res = tokio::task::spawn_blocking(move || {
            let msg = git_init_repo(&ws)?;
            let status = git_status_summary(&ws);
            Ok::<_, String>((msg, status))
        })
        .await
        .unwrap_or_else(|e| Err(e.to_string()));
        match res {
            Ok((msg, status)) => {
                emit(&app, "ideGitActionResult", json!({ "workspace": workspace, "ok": true, "message": msg }));
                emit(&app, "ideGitStatusResult", json!({ "workspace": workspace, "status": status }));
                super::ops_ide::emit_page(&app, Some(msg), None);
            }
            Err(err) => emit(&app, "ideGitActionResult", json!({ "workspace": workspace, "ok": false, "error": err })),
        }
    });
}

fn git_stage(app: &AppHandle, payload: &Value) {
    let Some(ws) = checked_workspace(app, payload) else { return };
    let rel = payload["path"].as_str().unwrap_or_default().to_string();
    git_simple_op(app, ws, move |dir| git_stage_file(dir, &rel));
}

fn git_stage_all_op(app: &AppHandle, payload: &Value) {
    let Some(ws) = checked_workspace(app, payload) else { return };
    git_simple_op(app, ws, git_stage_all);
}

fn git_unstage(app: &AppHandle, payload: &Value) {
    let Some(ws) = checked_workspace(app, payload) else { return };
    let rel = payload["path"].as_str().unwrap_or_default().to_string();
    git_simple_op(app, ws, move |dir| git_unstage_file(dir, &rel));
}

fn git_unstage_all_op(app: &AppHandle, payload: &Value) {
    let Some(ws) = checked_workspace(app, payload) else { return };
    git_simple_op(app, ws, git_unstage_all);
}

fn git_discard(app: &AppHandle, payload: &Value) {
    let Some(ws) = checked_workspace(app, payload) else { return };
    let rel = payload["path"].as_str().unwrap_or_default().to_string();
    let untracked = payload["untracked"].as_bool().unwrap_or(false);
    git_simple_op(app, ws, move |dir| git_discard_file(dir, &rel, untracked));
}

fn git_remote_op(app: &AppHandle, payload: &Value, kind: &'static str) {
    let Some(ws) = checked_workspace(app, payload) else { return };
    git_simple_op(app, ws, move |dir| match kind {
        "fetch" => git_fetch(dir),
        "pull" => git_pull(dir),
        _ => git_push(dir),
    });
}

fn git_simple_op<F>(app: &AppHandle, ws: PathBuf, f: F)
where
    F: FnOnce(&std::path::Path) -> Result<String, String> + Send + 'static,
{
    let workspace = ws.clone();
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let res = tokio::task::spawn_blocking(move || {
            let msg = f(&ws)?;
            let status = git_status_summary(&ws);
            Ok::<_, String>((msg, status))
        })
        .await
        .unwrap_or_else(|e| Err(e.to_string()));
        match res {
            Ok((msg, status)) => {
                emit(&app, "ideGitActionResult", json!({ "workspace": workspace, "ok": true, "message": msg }));
                emit(&app, "ideGitStatusResult", json!({ "workspace": workspace, "status": status }));
            }
            Err(err) => emit(&app, "ideGitActionResult", json!({ "workspace": workspace, "ok": false, "error": err })),
        }
    });
}

fn git_gen_message(app: &AppHandle, payload: &Value) {
    let Some(ws) = checked_workspace(app, payload) else { return };
    let workspace = ws.clone();
    let paths = app.state::<AppState>().paths.clone();
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let summary = tokio::task::spawn_blocking(move || git_diff_summary_for_ai(&ws))
            .await
            .unwrap_or_default();
        if summary.trim().is_empty() {
            return emit(&app, "ideGitMessageGenerated", json!({ "workspace": workspace, "ok": false, "error": "No changes to summarize." }));
        }
        let sys = "Generate a concise Conventional Commit message (one line, <= 72 chars, no quotes, no markdown fences, e.g. 'feat(ui): add commit graph panel') describing the git diff.".to_string();
        match super::ops_ide_ai::run_llm(&paths, sys, summary, true).await {
            Ok((raw, _)) => {
                let msg = raw
                    .trim()
                    .trim_matches('`')
                    .trim_matches('"')
                    .lines()
                    .next()
                    .unwrap_or_default()
                    .trim()
                    .to_string();
                emit(&app, "ideGitMessageGenerated", json!({ "workspace": workspace, "ok": true, "message": msg }));
            }
            Err(err) => emit(&app, "ideGitMessageGenerated", json!({ "workspace": workspace, "ok": false, "error": err })),
        }
    });
}

fn git_diff(app: &AppHandle, payload: &Value) {
    let Some(ws) = checked_workspace(app, payload) else { return };
    let rel = payload["path"].as_str().unwrap_or_default().to_string();
    let staged = payload["staged"].as_bool().unwrap_or(false);
    let workspace = ws.clone();
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let rel_clone = rel.clone();
        let res = tokio::task::spawn_blocking(move || git_file_diff_mode(&ws, &rel_clone, staged))
            .await
            .unwrap_or_else(|e| Err(e.to_string()));
        match res {
            Ok(diff) => emit(&app, "ideGitDiffResult", json!({ "workspace": workspace, "path": rel, "staged": staged, "ok": true, "diff": diff })),
            Err(err) => emit(&app, "ideGitDiffResult", json!({ "workspace": workspace, "path": rel, "staged": staged, "ok": false, "error": err })),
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
