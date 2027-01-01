use agentic_core::ide::{
    DiagnosticItem, build_autofix_prompt, build_fim_prompt, build_inline_prompt, compute_line_diff,
    run_diagnostics, safe_resolve, strip_code_fences, create_file_exclusive, rename_file_exclusive,
};
use agentic_core::llm::{
    CONNECT_TIMEOUT, ChatRequest, LlmClient, SwitchMode, configured_models, resolve_models,
};
use agentic_core::settings::{AppPaths, load_settings};
use agentic_core::swe::build_repo_map;
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::ops_ide::checked_workspace;
use crate::agent_host::panel_ui::emit;
use crate::state::AppState;

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    match op {
        "ideComplete" => tab_supercomplete(app, payload),
        "ideInlineEdit" => inline_command(app, payload),
        "ideDiagnostics" => diagnostics(app, payload),
        "ideAutoFix" => auto_fix(app, payload),
        "ideCreateFile" => create_file(app, payload),
        "ideRenameFile" => rename_file(app, payload),
        "ideDeleteFile" => delete_file(app, payload),
        "ideSymbols" => list_symbols(app, payload),
        _ => return false,
    }
    true
}

pub(super) async fn run_llm(paths: &AppPaths, sys: String, usr: String, prefer_fast: bool) -> Result<(String, String), String> {
    let settings = load_settings(paths);
    let mut configured = configured_models(settings.models.clone()).map_err(str::to_string)?;
    let http = reqwest::Client::builder().connect_timeout(CONNECT_TIMEOUT).build().unwrap_or_default();
    configured = resolve_models(&http, configured).await;
    if configured.is_empty() {
        return Err("No configured LLM model found. Set up a provider in Settings.".into());
    }
    if prefer_fast && !settings.auxiliary_model.trim().is_empty() {
        if let Some(pos) = configured.iter().position(|m| m.display_label() == settings.auxiliary_model) {
            let aux = configured.remove(pos);
            configured.insert(0, aux);
        }
    }
    let model_name = configured[0].display_label().to_string();
    let req = ChatRequest {
        models: configured, priority_count: 1, mode: SwitchMode::parse(&settings.ai_switch_mode),
        messages: vec![json!({ "role": "system", "content": sys }), json!({ "role": "user", "content": usr })],
        tools: Vec::new(), auxiliary_label: settings.auxiliary_model.clone(),
        global_effort: if prefer_fast { Some("low") } else { None },
    };
    let reply = LlmClient::new(http).chat(req).await?;
    Ok((reply.content, model_name))
}

fn tab_supercomplete(app: &AppHandle, payload: &Value) {
    let Some(workspace) = checked_workspace(app, payload) else { return };
    let req_id = payload["requestId"].as_u64().unwrap_or(0);
    let path = payload["path"].as_str().unwrap_or_default().to_string();
    let prefix = payload["prefix"].as_str().unwrap_or_default().to_string();
    let suffix = payload["suffix"].as_str().unwrap_or_default().to_string();
    let (paths, app) = (app.state::<AppState>().paths.clone(), app.clone());
    tauri::async_runtime::spawn(async move {
        let (sys, usr) = build_fim_prompt(&path, &prefix, &suffix);
        match run_llm(&paths, sys, usr, true).await {
            Ok((raw, model)) => emit(&app, "ideCompletion", json!({ "workspace": workspace,
                "ok": true, "requestId": req_id, "path": path, "suggestion": strip_code_fences(&raw), "model": model,
            })),
            Err(err) => emit(&app, "ideCompletion", json!({ "workspace": workspace, "ok": false, "requestId": req_id, "path": path, "error": err })),
        }
    });
}

fn inline_command(app: &AppHandle, payload: &Value) {
    let Some(workspace) = checked_workspace(app, payload) else { return };
    let path = payload["path"].as_str().unwrap_or_default().to_string();
    let instruction = payload["instruction"].as_str().unwrap_or_default().trim().to_string();
    let content = payload["content"].as_str().unwrap_or_default().to_string();
    let selection = payload["selection"].as_str().map(str::to_string);
    if instruction.is_empty() {
        return emit(app, "ideProposal", json!({ "workspace": workspace, "ok": false, "error": "Enter an inline edit instruction." }));
    }
    let (paths, app) = (app.state::<AppState>().paths.clone(), app.clone());
    tauri::async_runtime::spawn(async move {
        let (sys, usr) = build_inline_prompt(&path, &instruction, &content, selection.as_deref());
        match run_llm(&paths, sys, usr, false).await {
            Ok((raw, model)) => {
                let proposed = strip_code_fences(&raw);
                let diff = compute_line_diff(&content, &proposed);
                emit(&app, "ideProposal", json!({ "workspace": workspace,
                    "ok": true, "path": path, "title": format!("⌘I: {instruction} ({model})"),
                    "original": content, "proposed": proposed, "diff": diff,
                }));
            }
            Err(err) => emit(&app, "ideProposal", json!({ "workspace": workspace, "ok": false, "path": path, "error": err })),
        }
    });
}

fn diagnostics(app: &AppHandle, payload: &Value) {
    let active = payload["path"].as_str().map(str::to_string);
    let Some(ws) = checked_workspace(app, payload) else { return };
    let workspace = ws.clone();
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let report = tokio::task::spawn_blocking(move || run_diagnostics(&ws, active.as_deref())).await.ok();
        emit(&app, "ideDiagnosticsResult", json!({ "workspace": workspace, "ok": report.is_some(), "report": report }));
    });
}

fn auto_fix(app: &AppHandle, payload: &Value) {
    let Some(workspace) = checked_workspace(app, payload) else { return };
    let path = payload["path"].as_str().unwrap_or_default().to_string();
    let content = payload["content"].as_str().unwrap_or_default().to_string();
    let items: Vec<DiagnosticItem> = serde_json::from_value(payload["diagnostics"].clone()).unwrap_or_default();
    if items.is_empty() {
        return emit(app, "ideProposal", json!({ "workspace": workspace, "ok": false, "error": "No diagnostics to auto-fix." }));
    }
    let (paths, app) = (app.state::<AppState>().paths.clone(), app.clone());
    tauri::async_runtime::spawn(async move {
        let (sys, usr) = build_autofix_prompt(&path, &content, &items);
        match run_llm(&paths, sys, usr, false).await {
            Ok((raw, model)) => {
                let proposed = strip_code_fences(&raw);
                let diff = compute_line_diff(&content, &proposed);
                emit(&app, "ideProposal", json!({ "workspace": workspace,
                    "ok": true, "path": path, "title": format!("Diagnostic Auto-Fix ({model})"),
                    "original": content, "proposed": proposed, "diff": diff,
                }));
            }
            Err(err) => emit(&app, "ideProposal", json!({ "workspace": workspace, "ok": false, "path": path, "error": err })),
        }
    });
}

fn create_file(app: &AppHandle, payload: &Value) {
    let Some(ws) = checked_workspace(app, payload) else { return };
    let rel = payload["path"].as_str().unwrap_or_default().trim();
    match create_file_exclusive(&ws, rel) {
        Ok(()) => {
            super::ops_ide::handle(app, "idePage", &json!({}));
            super::ops_ide::handle(app, "ideReadFile", payload);
        }
        Err(err) => emit(app, "ideFileSaved", json!({ "ok": false, "workspace": ws, "path": rel, "error": err })),
    }
}

fn rename_file(app: &AppHandle, payload: &Value) {
    change_file(app, payload, Some(payload["to"].as_str().unwrap_or_default().trim()));
}

fn delete_file(app: &AppHandle, payload: &Value) {
    change_file(app, payload, None);
}

fn change_file(app: &AppHandle, payload: &Value, to: Option<&str>) {
    let Some(ws) = checked_workspace(app, payload) else { return };
    let from = payload[if to.is_some() { "from" } else { "path" }].as_str().unwrap_or_default().trim();
    let result = match to {
        Some(dest) => rename_file_exclusive(&ws, from, dest),
        None => safe_resolve(&ws, from).and_then(|src| std::fs::remove_file(src).map_err(|e| e.to_string())),
    };
    if let Err(err) = result {
        return emit(app, "ideFileSaved", json!({ "ok": false, "workspace": ws, "path": from, "error": err }));
    }
    emit(app, "ideFileChanged", json!({ "workspace": ws, "from": from, "to": to }));
    super::ops_ide::handle(app, "idePage", &json!({}));
}

fn list_symbols(app: &AppHandle, payload: &Value) {
    let query = payload["query"].as_str().unwrap_or_default().trim().to_string();
    let Some(ws) = checked_workspace(app, payload) else { return };
    let report = build_repo_map(&ws, (!query.is_empty()).then_some(query.as_str()), 60, 12);
    let (mut items, qlow) = (Vec::new(), query.to_ascii_lowercase());
    for f in report.files {
        for sym in f.symbols {
            if !qlow.is_empty() && !sym.to_ascii_lowercase().contains(&qlow) && !f.path.to_ascii_lowercase().contains(&qlow) {
                continue;
            }
            let line = sym.strip_prefix('L').and_then(|s| s.split(':').next()).and_then(|n| n.parse::<usize>().ok()).unwrap_or(1);
            items.push(json!({ "path": f.path, "line": line, "label": sym }));
            if items.len() >= 40 { break; }
        }
        if items.len() >= 40 { break; }
    }
    emit(app, "ideSymbolsResult", json!({ "workspace": ws, "query": query, "items": items }));
}
