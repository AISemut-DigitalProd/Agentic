use std::process::{Command, Stdio};

use agentic_core::obsidian::{
    build_vault_graph, read_note, remember_to_vault, resolve_vault_path, run_obsidian_sync,
    safe_vault_file, write_note,
};
use agentic_core::settings::{load_settings, save_settings};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use crate::agent_host::panel_ui::emit;
use crate::state::AppState;

const PAGE_EVENT: &str = "obsidianRender";
const NOTE_EVENT: &str = "obsidianNoteRender";
const GRAPH_MEMORY_LIMIT: usize = 90;

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    match op {
        "obsidianPage" => emit_page(app, None, None),
        "obsidianRead" => read_vault_note(app, payload["path"].as_str().unwrap_or_default()),
        "obsidianSaveNote" => save_vault_note(app, payload),
        "obsidianRemember" => save_memory(app, payload),
        "obsidianSync" => sync_vault(app),
        "obsidianOpen" => open_in_obsidian(app, payload["path"].as_str().unwrap_or_default()),
        "obsidianConfig" => save_config(app, payload),
        _ => return false,
    }
    true
}

fn emit_page(app: &AppHandle, notice: Option<String>, error: Option<String>) {
    let settings = load_settings(&app.state::<AppState>().paths);
    let vault = resolve_vault_path(&settings.obsidian_vault_path);
    let vault_str = vault.to_string_lossy().into_owned();
    let auto_sync = settings.obsidian_auto_sync;
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let graph = tokio::task::spawn_blocking(move || build_vault_graph(&vault, GRAPH_MEMORY_LIMIT))
            .await
            .unwrap_or_default();
        emit(
            &app,
            PAGE_EVENT,
            json!({
                "vaultPath": vault_str,
                "autoSync": auto_sync,
                "graph": graph,
                "notice": notice,
                "error": error,
            }),
        );
    });
}

fn read_vault_note(app: &AppHandle, rel: &str) {
    let settings = load_settings(&app.state::<AppState>().paths);
    let vault = resolve_vault_path(&settings.obsidian_vault_path);
    let body = match read_note(&vault, rel) {
        Ok(content) => json!({ "ok": true, "path": rel, "content": content }),
        Err(err) => json!({ "ok": false, "path": rel, "error": err }),
    };
    emit(app, NOTE_EVENT, body);
}

fn save_vault_note(app: &AppHandle, payload: &Value) {
    let rel = payload["path"].as_str().unwrap_or_default();
    let content = payload["content"].as_str().unwrap_or_default();
    let settings = load_settings(&app.state::<AppState>().paths);
    let vault = resolve_vault_path(&settings.obsidian_vault_path);
    match write_note(&vault, rel, content) {
        Ok(_) => emit_page(app, Some(format!("Saved {rel}")), None),
        Err(err) => emit_page(app, None, Some(err)),
    }
}

fn save_memory(app: &AppHandle, payload: &Value) {
    let title = payload["title"].as_str().unwrap_or_default();
    let content = payload["content"].as_str().unwrap_or_default();
    let project = payload["project"].as_str().unwrap_or("global");
    let tags: Vec<String> = payload["tags"]
        .as_str()
        .unwrap_or_default()
        .split([',', ' '])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect();
    let settings = load_settings(&app.state::<AppState>().paths);
    let vault = resolve_vault_path(&settings.obsidian_vault_path);
    match remember_to_vault(&vault, title, content, project, &tags) {
        Ok(rel) => emit_page(app, Some(format!("Saved shared memory: {rel}")), None),
        Err(err) => emit_page(app, None, Some(err)),
    }
}

fn sync_vault(app: &AppHandle) {
    let settings = load_settings(&app.state::<AppState>().paths);
    let vault = resolve_vault_path(&settings.obsidian_vault_path);
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let res = tokio::task::spawn_blocking(move || run_obsidian_sync(&vault))
            .await
            .unwrap_or_else(|e| Err(e.to_string()));
        match res {
            Ok(msg) => emit_page(&app, Some(msg), None),
            Err(err) => emit_page(&app, None, Some(err)),
        }
    });
}

fn open_in_obsidian(app: &AppHandle, rel: &str) {
    let settings = load_settings(&app.state::<AppState>().paths);
    let vault = resolve_vault_path(&settings.obsidian_vault_path);
    let Ok(full) = safe_vault_file(&vault, rel) else { return };
    let encoded: String = full
        .to_string_lossy()
        .chars()
        .map(|c| match c {
            ' ' => "%20".to_string(),
            '&' => "%26".to_string(),
            '#' => "%23".to_string(),
            other => other.to_string(),
        })
        .collect();
    let uri = format!("obsidian://open?path={encoded}");
    let _ = Command::new("/usr/bin/open")
        .arg(uri)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

fn save_config(app: &AppHandle, payload: &Value) {
    let paths = &app.state::<AppState>().paths;
    let mut settings = load_settings(paths);
    if let Some(p) = payload["vaultPath"].as_str() {
        settings.obsidian_vault_path = p.trim().to_string();
    }
    if let Some(v) = payload["autoSync"].as_bool() {
        settings.obsidian_auto_sync = v;
    }
    let _ = save_settings(paths, &settings);
    emit_page(app, Some("Obsidian settings saved.".into()), None);
}
