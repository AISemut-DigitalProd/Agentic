use std::path::PathBuf;

use agentic_core::settings::{load_settings, save_settings};
use agentic_core::swe::{
    commit_thread_changes, create_github_pr, file_visual_diff, prepare_pr_report,
    prune_thread_worktree, run_verify_cmd, squash_merge_thread,
};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::ops_swe::{emit_swe_page, ledger_store};
use crate::agent_host::panel_ui::emit;
use crate::state::AppState;

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    match op {
        "sweInspect" => inspect_thread(app, payload["id"].as_str().unwrap_or_default()),
        "sweFileDiff" => file_diff(app, payload),
        "sweReverify" => reverify_thread(app, payload["id"].as_str().unwrap_or_default()),
        "sweSquashMerge" => squash_merge(app, payload),
        "sweCreatePr" => create_pr(app, payload),
        "sweDiscard" => discard_thread(app, payload["id"].as_str().unwrap_or_default()),
        "sweOpenIde" => open_in_ide(app, payload["id"].as_str().unwrap_or_default()),
        _ => return false,
    }
    true
}

fn inspect_thread(app: &AppHandle, id: &str) {
    let store = ledger_store(&app.state::<AppState>().paths);
    let Ok(ledger) = store.load(id) else {
        return emit(app, "sweThreadDetail", json!({ "ok": false, "id": id, "error": "Thread not found." }));
    };
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let res = tokio::task::spawn_blocking(move || {
            let ws = PathBuf::from(&ledger.workspace);
            let pr = if !ledger.branch.is_empty() && ws.is_dir() {
                prepare_pr_report(&ws, &ledger.base_branch, Some(&ledger)).ok()
            } else {
                None
            };
            (ledger, pr)
        })
        .await;
        match res {
            Ok((ledger, pr)) => emit(&app, "sweThreadDetail", json!({ "ok": true, "ledger": ledger, "pr": pr })),
            Err(err) => emit(&app, "sweThreadDetail", json!({ "ok": false, "error": err.to_string() })),
        }
    });
}

fn file_diff(app: &AppHandle, payload: &Value) {
    let id = payload["id"].as_str().unwrap_or_default();
    let rel = payload["path"].as_str().unwrap_or_default();
    let store = ledger_store(&app.state::<AppState>().paths);
    let Ok(ledger) = store.load(id) else { return };
    let ws = PathBuf::from(&ledger.workspace);
    match file_visual_diff(&ws, &ledger.base_branch, rel) {
        Ok(diff) => emit(app, "sweFileDiffRender", json!({ "ok": true, "id": id, "path": rel, "diff": diff })),
        Err(err) => emit(app, "sweFileDiffRender", json!({ "ok": false, "id": id, "path": rel, "error": err })),
    }
}

fn reverify_thread(app: &AppHandle, id: &str) {
    let store = ledger_store(&app.state::<AppState>().paths);
    let Ok(ledger) = store.load(id) else { return };
    if ledger.verify_cmd.trim().is_empty() {
        return emit_swe_page(app, None, Some("No verify command set on this thread.".into()));
    }
    let id_owned = id.to_string();
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let ws = PathBuf::from(&ledger.workspace);
        let cmd = ledger.verify_cmd.clone();
        let out = tokio::task::spawn_blocking(move || run_verify_cmd(&ws, &cmd, 180)).await.ok();
        match out {
            Some(v) if v.ok => emit_swe_page(&app, Some(format!("Verify passed in {}ms.", v.duration_ms)), None),
            Some(v) => emit_swe_page(&app, None, Some(format!("Verify failed: {}", v.digest))),
            None => emit_swe_page(&app, None, Some("Verify task failed.".into())),
        }
        inspect_thread(&app, &id_owned);
    });
}

fn squash_merge(app: &AppHandle, payload: &Value) {
    let id = payload["id"].as_str().unwrap_or_default();
    let store = ledger_store(&app.state::<AppState>().paths);
    let Ok(mut ledger) = store.load(id) else {
        return emit_swe_page(app, None, Some("Thread not found.".into()));
    };
    if ledger.branch.is_empty() || ledger.repo_root.is_empty() {
        return emit_swe_page(app, None, Some("This thread is not backed by a Git worktree.".into()));
    }
    let msg = payload["message"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| format!("feat: {}", ledger.title));
    let wt = PathBuf::from(&ledger.worktree_path);
    let root = PathBuf::from(&ledger.repo_root);
    let _ = commit_thread_changes(&wt, &msg);
    match squash_merge_thread(&root, &ledger.base_branch, &ledger.branch, &msg) {
        Ok(_) => {
            ledger.status = "merged".into();
            ledger.touch();
            let _ = store.save(&ledger);
            emit_swe_page(app, Some(format!("Squash-merged '{}' into {}.", ledger.branch, ledger.base_branch)), None);
            inspect_thread(app, id);
        }
        Err(err) => emit_swe_page(app, None, Some(err)),
    }
}

fn create_pr(app: &AppHandle, payload: &Value) {
    let id = payload["id"].as_str().unwrap_or_default().to_string();
    let title = payload["title"].as_str().unwrap_or_default().trim().to_string();
    let body = payload["body"].as_str().unwrap_or_default().to_string();
    let draft = payload["draft"].as_bool().unwrap_or(true);
    let paths = app.state::<AppState>().paths.clone();
    let store = ledger_store(&paths);
    let Ok(mut ledger) = store.load(&id) else {
        return emit_swe_page(app, None, Some("Thread not found.".into()));
    };
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let wt = PathBuf::from(&ledger.worktree_path);
        let base = ledger.base_branch.clone();
        let branch = ledger.branch.clone();
        let res = tokio::task::spawn_blocking(move || create_github_pr(&wt, &base, &branch, &title, &body, draft))
            .await
            .unwrap_or_else(|e| Err(e.to_string()));
        match res {
            Ok(url) => {
                ledger.pr_url = url.clone();
                ledger.touch();
                let _ = store.save(&ledger);
                emit_swe_page(&app, Some(format!("PR created: {url}")), None);
                inspect_thread(&app, &id);
            }
            Err(err) => emit_swe_page(&app, None, Some(err)),
        }
    });
}

fn discard_thread(app: &AppHandle, id: &str) {
    let store = ledger_store(&app.state::<AppState>().paths);
    if let Ok(ledger) = store.load(id) && !ledger.repo_root.is_empty() && !ledger.worktree_path.is_empty() {
        let _ = prune_thread_worktree(&PathBuf::from(&ledger.repo_root), &PathBuf::from(&ledger.worktree_path), &ledger.branch);
    }
    let _ = store.delete(id);
    emit_swe_page(app, Some(format!("Discarded thread & pruned worktree '{id}'.")), None);
}

fn open_in_ide(app: &AppHandle, id: &str) {
    let paths = &app.state::<AppState>().paths;
    let Ok(ledger) = ledger_store(paths).load(id) else { return };
    let mut settings = load_settings(paths);
    settings.ide_workspace_dir = ledger.workspace.clone();
    let _ = save_settings(paths, &settings);
    emit_swe_page(app, Some(format!("IDE Studio switched to worktree: {}", ledger.workspace)), None);
}
