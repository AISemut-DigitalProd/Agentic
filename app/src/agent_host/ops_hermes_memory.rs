use agentic_core::memory::{
    HonchoConfig, PersonaDocs, PersonaStore, StateDb, honcho_query, honcho_store_message,
    load_honcho_config, save_honcho_config,
};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::bot_daemon::{read_hub_secret, write_hub_secret};
use super::ops_hermes_hub::hub_root;
use crate::agent_host::panel_ui::emit;
use crate::state::AppState;

const HONCHO_KEY: &str = "honcho:api_key";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    match op {
        "hermesMemoryLoad" => load_memory_view(app, payload),
        "hermesFtsInsert" => insert_fts(app, payload),
        "hermesPersonaSave" => save_persona(app, payload),
        "hermesHonchoSave" => save_honcho(app, payload),
        "hermesHonchoQuery" => query_honcho(app, payload),
        _ => return false,
    }
    true
}

fn hydrated_honcho(app: &AppHandle) -> HonchoConfig {
    let paths = &app.state::<AppState>().paths;
    let mut cfg = load_honcho_config(&hub_root(app).join("honcho.json"));
    cfg.api_key = read_hub_secret(paths, HONCHO_KEY, &cfg.api_key);
    cfg
}

fn load_memory_view(app: &AppHandle, payload: &Value) {
    let profile = payload["profile"].as_str().unwrap_or("mochi-main");
    let query = payload["query"].as_str().unwrap_or_default();
    let root = hub_root(app);
    let (hits, stats) = match StateDb::open(&root.join("state.db")) {
        Ok(db) => (db.search(query, None, 30).unwrap_or_default(), Some(db.stats())),
        Err(_) => (Vec::new(), None),
    };
    let persona = PersonaStore::new(root.join("personas")).load(profile);
    let mut honcho = hydrated_honcho(app);
    let has_key = !honcho.api_key.is_empty();
    honcho.api_key.clear();
    emit(app, "hermesMemoryRender", json!({
        "profile": profile, "query": query, "hits": hits, "stats": stats,
        "persona": persona, "honcho": honcho, "honchoHasKey": has_key,
    }));
}

fn insert_fts(app: &AppHandle, payload: &Value) {
    let root = hub_root(app);
    let profile = payload["profile"].as_str().unwrap_or("mochi-main");
    let kind = payload["kind"].as_str().unwrap_or("memory");
    let title = payload["title"].as_str().unwrap_or("Note").trim();
    let content = payload["content"].as_str().unwrap_or_default().trim();
    let tags = payload["tags"].as_str().unwrap_or_default().trim();
    if content.is_empty() { return; }
    let _ = StateDb::open(&root.join("state.db")).and_then(|db| db.insert(kind, profile, title, content, tags));
    let honcho = hydrated_honcho(app);
    if honcho.enabled && honcho.backend == "honcho" {
        let (prof, body) = (profile.to_string(), format!("{title}: {content}"));
        tauri::async_runtime::spawn(async move { let _ = honcho_store_message(&honcho, &prof, &body).await; });
    }
    load_memory_view(app, &json!({ "profile": profile, "query": "" }));
}

fn save_persona(app: &AppHandle, payload: &Value) {
    let root = hub_root(app);
    let profile = payload["profile"].as_str().unwrap_or("mochi-main").to_string();
    let docs = PersonaDocs {
        profile: profile.clone(),
        soul: payload["soul"].as_str().unwrap_or_default().to_string(),
        memory: payload["memory"].as_str().unwrap_or_default().to_string(),
        user: payload["user"].as_str().unwrap_or_default().to_string(),
    };
    let res = PersonaStore::new(root.join("personas")).save(&docs);
    let _ = StateDb::open(&root.join("state.db")).and_then(|db| {
        db.insert("memory", &profile, "Persona Updated", &format!("Updated SOUL/MEMORY/USER for {profile}"), "persona")
    });
    emit(app, "hermesMemoryNotice", json!({
        "ok": res.is_ok(),
        "message": res.map(|()| format!("Saved SOUL.md, MEMORY.md, USER.md for @{profile}.")).unwrap_or_else(|e| e),
    }));
    load_memory_view(app, &json!({ "profile": profile, "query": "" }));
}

fn save_honcho(app: &AppHandle, payload: &Value) {
    let paths = &app.state::<AppState>().paths;
    let path = hub_root(app).join("honcho.json");
    let prev = load_honcho_config(&path);
    let incoming_key = payload["apiKey"].as_str().unwrap_or_default().trim();
    if !incoming_key.is_empty() {
        write_hub_secret(paths, HONCHO_KEY, incoming_key);
    }
    let cfg = HonchoConfig {
        enabled: payload["enabled"].as_bool().unwrap_or(prev.enabled),
        backend: payload["backend"].as_str().unwrap_or(&prev.backend).trim().into(),
        base_url: payload["baseUrl"].as_str().unwrap_or(&prev.base_url).trim().into(),
        workspace_id: payload["workspaceId"].as_str().unwrap_or(&prev.workspace_id).trim().into(),
        peer_id: payload["peerId"].as_str().unwrap_or(&prev.peer_id).trim().into(),
        api_key: String::new(),
    };
    let res = save_honcho_config(&path, &cfg);
    emit(app, "hermesMemoryNotice", json!({
        "ok": res.is_ok(),
        "message": res.map(|()| format!("Saved Pluggable Memory backend ({}, key in Keychain).", cfg.backend)).unwrap_or_else(|e| e),
    }));
    load_memory_view(app, &json!({ "profile": payload["profile"].as_str().unwrap_or("mochi-main") }));
}

fn query_honcho(app: &AppHandle, payload: &Value) {
    let query = payload["query"].as_str().unwrap_or_default().trim().to_string();
    if query.is_empty() { return; }
    let cfg = hydrated_honcho(app);
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let body = match honcho_query(&cfg, &query).await {
            Ok(ans) => json!({ "ok": true, "message": ans }),
            Err(err) => json!({ "ok": false, "message": err }),
        };
        emit(&app, "hermesMemoryNotice", body);
    });
}
