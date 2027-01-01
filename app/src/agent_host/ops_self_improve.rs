use agentic_core::harness::{
    add_manual_lesson_at, format_status, load_library_at, prune_lesson_at, vote_lesson_at,
};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use crate::agent_host::panel_ui::emit;
use crate::state::AppState;

const RENDER_EVENT: &str = "selfImproveRender";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    match op {
        "selfImprovePage" => render(app, None),
        "selfImproveVote" => {
            let id = payload["id"].as_str().unwrap_or_default().trim();
            let positive = payload["positive"].as_bool().unwrap_or(true);
            let path = app.state::<AppState>().paths.harness_library_file();
            let msg = match vote_lesson_at(&path, id, positive) {
                Ok(_) => None,
                Err(e) => Some(e),
            };
            render(app, msg);
        }
        "selfImprovePrune" => {
            let id = payload["id"].as_str().unwrap_or_default().trim();
            let path = app.state::<AppState>().paths.harness_library_file();
            let msg = prune_lesson_at(&path, id).err();
            render(app, msg);
        }
        "selfImproveAdd" => {
            let path = app.state::<AppState>().paths.harness_library_file();
            let kind = payload["kind"].as_str().unwrap_or("tool");
            let scope = payload["scope"].as_str().unwrap_or("general");
            let lesson = payload["lesson"].as_str().unwrap_or_default();
            let keywords: Vec<String> = payload["keywords"]
                .as_str()
                .unwrap_or_default()
                .split([',', ' '])
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect();
            let msg = add_manual_lesson_at(&path, kind, scope, lesson, &keywords).err();
            render(app, msg);
        }
        _ => return false,
    }
    true
}

fn render(app: &AppHandle, error: Option<String>) {
    let path = app.state::<AppState>().paths.harness_library_file();
    let library = load_library_at(&path);
    let summary = format_status(&library);
    let lessons: Vec<Value> = library
        .lessons
        .iter()
        .map(|l| {
            json!({
                "id": l.id,
                "kind": l.kind.tag(),
                "scope": l.scope,
                "lesson": l.lesson,
                "keywords": l.keywords,
                "successes": l.successes,
                "failures": l.failures,
                "updatedAt": l.updated_at,
            })
        })
        .collect();
    emit(
        app,
        RENDER_EVENT,
        json!({
            "summary": summary,
            "lessons": lessons,
            "error": error,
        }),
    );
}
