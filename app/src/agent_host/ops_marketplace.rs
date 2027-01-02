use std::collections::HashSet;
use std::fs;

use agentic_core::mcp::{InstallRequest, McpConfig};
use agentic_core::memory::{MemoryStore, MemoryTarget};
use agentic_core::obsidian::{
    parse_unified_mcps, parse_unified_skills, remember_to_vault, resolve_vault_path,
};
use agentic_core::settings::load_settings;
use agentic_core::skills::SkillLibrary;
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use crate::agent_host::ops_extras::ops_plugins_catalog::{
    catalog_json, collect_plugins_catalog, install_plugin_skills, open_external_url,
    sync_online_catalog,
};
use crate::agent_host::panel_ui::emit;
use crate::state::AppState;

const PAGE_EVENT: &str = "marketplaceRender";
const PREVIEW_EVENT: &str = "marketplaceSkillPreview";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    match op {
        "marketplacePage" => emit_page(app, None, None),
        "marketplacePreviewSkill" => preview_skill(app, payload),
        "marketplaceInstallSkill" => install_skill(app, payload),
        "marketplaceSaveSkill" => save_skill(app, payload),
        "marketplaceDeleteSkill" => delete_skill(app, payload),
        "marketplaceInstallMcp" => install_mcp(app, payload),
        "marketplaceToggleMcp" => toggle_mcp(app, payload),
        "marketplaceRemoveMcp" => remove_mcp(app, payload),
        "marketplaceAddMemory" => add_memory(app, payload),
        "marketplaceRemoveMemory" => remove_memory(app, payload),
        "marketplaceSyncOnline" => sync_online(app),
        "marketplaceInstallPlugin" => install_plugin(app, payload),
        "marketplaceOpenExternal" => open_ext(app, payload),
        _ => return false,
    }
    true
}

fn emit_page(app: &AppHandle, notice: Option<String>, error: Option<String>) {
    let paths = &app.state::<AppState>().paths;
    let settings = load_settings(paths);
    let vault = resolve_vault_path(&settings.obsidian_vault_path);
    let skills_lib = SkillLibrary::new(paths.skills_dir(), paths.skill_ledger_file());
    let installed_skills = skills_lib.summaries();
    let installed_names: HashSet<String> = installed_skills.iter().map(|s| s.name.to_ascii_lowercase()).collect();
    let discover_skills: Vec<Value> = parse_unified_skills(&vault)
        .into_iter()
        .map(|s| {
            let installed = installed_names.contains(&s.name.to_ascii_lowercase());
            json!({ "name": s.name, "description": s.description, "path": s.path, "category": s.category, "source": s.source, "installed": installed })
        })
        .collect();
    let installed_json: Vec<Value> = installed_skills
        .into_iter()
        .map(|s| json!({ "name": s.name, "description": s.description, "provenance": s.provenance, "importedFrom": s.imported_from }))
        .collect();
    let mcp_cfg = McpConfig::new(paths.mcp_file());
    let local_mcps = mcp_cfg.servers();
    let catalog_mcps: Vec<Value> = parse_unified_mcps(&vault)
        .into_iter()
        .map(|m| {
            let found = local_mcps.iter().find(|s| s.name.eq_ignore_ascii_case(&m.name));
            json!({
                "name": m.name, "description": m.description, "command": m.command, "args": m.args,
                "url": m.url, "sources": m.sources, "category": m.category,
                "installed": found.is_some(), "enabled": found.is_some_and(|s| s.enabled),
            })
        })
        .collect();
    let local_mcp_json: Vec<Value> = local_mcps
        .iter()
        .map(|s| {
            let (transport, target) = s.transport();
            json!({ "name": s.name, "enabled": s.enabled, "transport": transport, "target": target })
        })
        .collect();
    let mem_store = MemoryStore::at(paths.memory_dir());
    let mem_curated = mem_store.list(MemoryTarget::Memory);
    let mem_user = mem_store.list(MemoryTarget::User);
    let (plugins_catalog, online_synced_at) = collect_plugins_catalog(paths, &installed_names);
    emit(app, PAGE_EVENT, json!({
        "pluginsCatalog": catalog_json(plugins_catalog),
        "onlineSyncedAt": online_synced_at,
        "discoverSkills": discover_skills,
        "installedSkills": installed_json,
        "catalogMcps": catalog_mcps,
        "localMcps": local_mcp_json,
        "memories": { "memory": mem_curated, "user": mem_user },
        "notice": notice,
        "error": error,
    }));
}

fn preview_skill(app: &AppHandle, payload: &Value) {
    let name = payload["name"].as_str().unwrap_or_default();
    let path = payload["path"].as_str().unwrap_or_default();
    let paths = &app.state::<AppState>().paths;
    let lib = SkillLibrary::new(paths.skills_dir(), paths.skill_ledger_file());
    let md = if !path.is_empty() {
        fs::read_to_string(path).map_err(|e| e.to_string())
    } else {
        lib.read_markdown(name)
    };
    let body = match md {
        Ok(markdown) => json!({ "ok": true, "name": name, "path": path, "markdown": markdown }),
        Err(err) => json!({ "ok": false, "name": name, "error": err }),
    };
    emit(app, PREVIEW_EVENT, body);
}

fn install_skill(app: &AppHandle, payload: &Value) {
    let name = payload["name"].as_str().unwrap_or_default().trim();
    let path = payload["path"].as_str().unwrap_or_default().trim();
    if name.is_empty() || path.is_empty() {
        return emit_page(app, None, Some("Skill name and canonical path are required.".into()));
    }
    let Ok(markdown) = fs::read_to_string(path) else {
        return emit_page(app, None, Some(format!("Could not read {path}")));
    };
    let paths = &app.state::<AppState>().paths;
    let lib = SkillLibrary::new(paths.skills_dir(), paths.skill_ledger_file());
    match lib.create(name, &markdown) {
        Ok(_) => emit_page(app, Some(format!("Installed skill '{name}' into MochiAgent.")), None),
        Err(err) => emit_page(app, None, Some(err)),
    }
}

fn save_skill(app: &AppHandle, payload: &Value) {
    let name = payload["name"].as_str().unwrap_or_default().trim();
    let markdown = payload["markdown"].as_str().unwrap_or_default();
    let paths = &app.state::<AppState>().paths;
    let lib = SkillLibrary::new(paths.skills_dir(), paths.skill_ledger_file());
    match lib.create(name, markdown) {
        Ok(_) => emit_page(app, Some(format!("Saved skill '{name}'.")), None),
        Err(err) => emit_page(app, None, Some(err)),
    }
}

fn delete_skill(app: &AppHandle, payload: &Value) {
    let name = payload["name"].as_str().unwrap_or_default().trim();
    let p = &app.state::<AppState>().paths;
    match SkillLibrary::new(p.skills_dir(), p.skill_ledger_file()).delete(name) {
        Ok(_) => emit_page(app, Some(format!("Deleted skill '{name}'.")), None),
        Err(err) => emit_page(app, None, Some(err)),
    }
}

fn install_mcp(app: &AppHandle, payload: &Value) {
    let name = payload["name"].as_str().unwrap_or_default().trim().to_string();
    let str_opt = |k: &str| payload[k].as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
    let args = payload["args"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect()).unwrap_or_default();
    let req = InstallRequest { name: name.clone(), command: str_opt("command"), args, url: str_opt("url"), env: Default::default() };
    match McpConfig::new(app.state::<AppState>().paths.mcp_file()).install(&req) {
        Ok(msg) => emit_page(app, Some(msg), None),
        Err(err) => emit_page(app, None, Some(err)),
    }
}

fn toggle_mcp(app: &AppHandle, payload: &Value) {
    let name = payload["name"].as_str().unwrap_or_default().trim();
    let enabled = payload["enabled"].as_bool().unwrap_or(true);
    match McpConfig::new(app.state::<AppState>().paths.mcp_file()).set_enabled(name, enabled) {
        Ok(()) => emit_page(app, Some(format!("MCP '{name}' {}.", if enabled { "enabled" } else { "disabled" })), None),
        Err(err) => emit_page(app, None, Some(err)),
    }
}

fn remove_mcp(app: &AppHandle, payload: &Value) {
    let name = payload["name"].as_str().unwrap_or_default().trim();
    match McpConfig::new(app.state::<AppState>().paths.mcp_file()).remove(name) {
        Ok(()) => emit_page(app, Some(format!("Removed MCP server '{name}'.")), None),
        Err(err) => emit_page(app, None, Some(err)),
    }
}

fn add_memory(app: &AppHandle, payload: &Value) {
    let text = payload["text"].as_str().unwrap_or_default().trim();
    let target = if payload["target"].as_str() == Some("user") { MemoryTarget::User } else { MemoryTarget::Memory };
    let paths = &app.state::<AppState>().paths;
    let store = MemoryStore::at(paths.memory_dir());
    match store.add(target, text) {
        Ok(msg) => {
            if payload["syncObsidian"].as_bool().unwrap_or(false) {
                let settings = load_settings(paths);
                let vault = resolve_vault_path(&settings.obsidian_vault_path);
                let title: String = text.chars().take(48).collect();
                let _ = remember_to_vault(&vault, &title, text, "MochiAgent", &["marketplace".into()]);
            }
            emit_page(app, Some(msg), None);
        }
        Err(err) => emit_page(app, None, Some(err)),
    }
}

fn remove_memory(app: &AppHandle, payload: &Value) {
    let text = payload["text"].as_str().unwrap_or_default().trim();
    let target = if payload["target"].as_str() == Some("user") { MemoryTarget::User } else { MemoryTarget::Memory };
    let store = MemoryStore::at(app.state::<AppState>().paths.memory_dir());
    match store.remove(target, text) {
        Ok(msg) => emit_page(app, Some(msg), None),
        Err(err) => emit_page(app, None, Some(err)),
    }
}

fn sync_online(app: &AppHandle) {
    let paths = &app.state::<AppState>().paths;
    match sync_online_catalog(paths) {
        Ok(msg) => emit_page(app, Some(msg), None),
        Err(err) => emit_page(app, None, Some(err)),
    }
}

fn install_plugin(app: &AppHandle, payload: &Value) {
    let paths = &app.state::<AppState>().paths;
    match install_plugin_skills(paths, payload) {
        Ok(msg) => emit_page(app, Some(msg), None),
        Err(err) => emit_page(app, None, Some(err)),
    }
}

fn open_ext(app: &AppHandle, payload: &Value) {
    if let Err(err) = open_external_url(payload) {
        emit_page(app, None, Some(err));
    }
}
