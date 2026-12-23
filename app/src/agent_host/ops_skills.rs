use std::path::PathBuf;

use agentic_core::settings::home_dir;
use agentic_core::skills::{
    ImportChoice, SkillLibrary, SkillSummary, import_skills, list_import_candidates,
};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::panel_ui::emit;
use crate::state::AppState;

const LIST_OP: &str = "skillsList";
const VIEW_OP: &str = "skillsView";
const DELETE_OP: &str = "skillsDelete";
const SCAN_OP: &str = "skillsScan";
const IMPORT_OP: &str = "skillsImport";
const EXPORT_OP: &str = "skillsExport";
const LIST_EVENT: &str = "skillsListed";
const VIEW_EVENT: &str = "skillsViewed";
const DELETE_EVENT: &str = "skillsDeleted";
const SCAN_EVENT: &str = "skillsScanned";
const IMPORT_EVENT: &str = "skillsImported";
const EXPORT_EVENT: &str = "skillsExported";
const NAME_KEY: &str = "name";
const OUT_KEY: &str = "out";
const CHOICES_KEY: &str = "choices";
const AGENT_KEY: &str = "agent";
const DEFAULT_EXPORT_DIR: &str = "skills-export";
const MISSING_NAME: &str = "a skill name is required";
const MISSING_OUT: &str = "an output folder is required";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    match op {
        LIST_OP => emit(app, LIST_EVENT, list(app)),
        VIEW_OP => emit(app, VIEW_EVENT, view(app, payload)),
        DELETE_OP => emit(app, DELETE_EVENT, delete(app, payload)),
        SCAN_OP => emit(app, SCAN_EVENT, scan()),
        IMPORT_OP => emit(app, IMPORT_EVENT, import(app, payload)),
        EXPORT_OP => emit(app, EXPORT_EVENT, export(app, payload)),
        _ => return false,
    }
    true
}

fn library(app: &AppHandle) -> SkillLibrary {
    let paths = &app.state::<AppState>().paths;
    SkillLibrary::new(paths.skills_dir(), paths.skill_ledger_file())
}

fn summary_json(summary: SkillSummary) -> Value {
    json!({
        "name": summary.name,
        "description": summary.description,
        "provenance": summary.provenance,
        "importedFrom": summary.imported_from,
    })
}

fn list(app: &AppHandle) -> Value {
    let skills: Vec<Value> = library(app)
        .summaries()
        .into_iter()
        .map(summary_json)
        .collect();
    let export_dir = app
        .state::<AppState>()
        .paths
        .workspace_dir()
        .join(DEFAULT_EXPORT_DIR);
    json!({"ok": true, "skills": skills, "exportDir": export_dir})
}

fn name_of(payload: &Value) -> Option<&str> {
    payload[NAME_KEY].as_str().filter(|name| !name.is_empty())
}

fn view(app: &AppHandle, payload: &Value) -> Value {
    let Some(name) = name_of(payload) else {
        return json!({"ok": false, "error": MISSING_NAME});
    };
    match library(app).read_markdown(name) {
        Ok(markdown) => json!({"ok": true, "name": name, "markdown": markdown}),
        Err(error) => json!({"ok": false, "error": error}),
    }
}

fn delete(app: &AppHandle, payload: &Value) -> Value {
    let Some(name) = name_of(payload) else {
        return json!({"ok": false, "error": MISSING_NAME});
    };
    match library(app).delete_skill(name) {
        Ok(removed) => json!({"ok": true, "name": removed}),
        Err(error) => json!({"ok": false, "error": error}),
    }
}

fn scan() -> Value {
    let candidates: Vec<Value> = list_import_candidates(&home_dir())
        .into_iter()
        .map(|found| json!({"agent": found.agent, "name": found.name, "bytes": found.bytes}))
        .collect();
    json!({"ok": true, "candidates": candidates})
}

fn choices_of(payload: &Value) -> Vec<ImportChoice> {
    payload[CHOICES_KEY]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|choice| {
            Some(ImportChoice {
                agent: choice[AGENT_KEY].as_str()?.to_string(),
                name: choice[NAME_KEY].as_str()?.to_string(),
            })
        })
        .collect()
}

fn import(app: &AppHandle, payload: &Value) -> Value {
    let report = import_skills(&home_dir(), &library(app), &choices_of(payload));
    json!({
        "ok": true,
        "imported": report.imported,
        "conflicts": report.conflicts,
        "failed": report.failed,
    })
}

fn export(app: &AppHandle, payload: &Value) -> Value {
    let Some(out) = payload[OUT_KEY].as_str().filter(|out| !out.is_empty()) else {
        return json!({"ok": false, "error": MISSING_OUT});
    };
    let library = library(app);
    let names: Vec<String> = match name_of(payload) {
        Some(name) => vec![name.to_string()],
        None => library
            .entries()
            .into_iter()
            .map(|entry| entry.name)
            .collect(),
    };
    let destination = PathBuf::from(out);
    let (written, failed): (Vec<_>, Vec<_>) = names
        .into_iter()
        .map(|name| (name.clone(), library.export_skill(&name, &destination)))
        .partition(|(_, result)| result.is_ok());
    json!({
        "ok": true,
        "exported": written.into_iter().map(|(name, _)| name).collect::<Vec<_>>(),
        "failed": failed.into_iter().map(|(name, _)| name).collect::<Vec<_>>(),
        "folder": out,
    })
}
