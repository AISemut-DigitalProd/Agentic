use agentic_core::checkpoint::unix_seconds;
use serde_json::{Value, json};
use tauri::AppHandle;

use super::panel_ui::emit;
use super::thread_ops::{delete_thread, load_thread, prompt_journal, thread_store, thread_summaries};
use super::title_flow::rename_thread;

const HISTORY_EVENT: &str = "histRender";
const PROMPT_FILL_EVENT: &str = "histFillPrompt";
const DELETED_EVENT: &str = "histDeleted";
const DELETED: &str = "Conversation deleted.";
const PROMPT_SCAN_LIMIT: usize = 500;
const PROMPT_SHOW_LIMIT: usize = 100;
const SECONDS_PER_DAY: u64 = 86_400;
const DAYS_PER_WEEK: u64 = 7;
const DAYS_PER_MONTH: u64 = 30;

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    match op {
        "histPage" => page(app, payload),
        "histOpen" => open(app, payload),
        "histRename" => rename(app, payload),
        "histDelete" => delete(app, payload),
        _ => return false,
    }
    true
}

fn range_seconds(range: &str) -> Option<u64> {
    let days = match range {
        "day" => 1,
        "week" => DAYS_PER_WEEK,
        "month" => DAYS_PER_MONTH,
        _ => return None,
    };
    Some(days * SECONDS_PER_DAY)
}

fn page(app: &AppHandle, payload: &Value) {
    let range = payload["range"].as_str().unwrap_or_default();
    let query = payload["q"]
        .as_str()
        .unwrap_or_default()
        .trim()
        .to_lowercase();
    let since = range_seconds(range).map_or(0, |span| unix_seconds().saturating_sub(span));
    let threads: Vec<_> = thread_summaries(app)
        .into_iter()
        .filter(|thread| thread.updated_at >= since)
        .filter(|thread| thread.title.to_lowercase().contains(&query))
        .collect();
    let mut prompts = prompt_journal(app).recent_texts(PROMPT_SCAN_LIMIT);
    prompts.reverse();
    prompts.dedup();
    let prompts: Vec<String> = prompts
        .into_iter()
        .filter(|text| text.to_lowercase().contains(&query))
        .take(PROMPT_SHOW_LIMIT)
        .collect();
    let history = json!({ "range": range, "threads": threads, "prompts": prompts });
    emit(app, HISTORY_EVENT, history);
}

fn open(app: &AppHandle, payload: &Value) {
    if let Some(id) = payload["id"].as_str().filter(|id| !id.is_empty()) {
        load_thread(app, id);
        return;
    }
    if let Some(text) = payload["text"].as_str().filter(|text| !text.trim().is_empty()) {
        if let Some(id) = thread_store(app).find_id_by_prompt(text) {
            load_thread(app, &id);
            return;
        }
        emit(app, PROMPT_FILL_EVENT, text);
    }
}

fn rename(app: &AppHandle, payload: &Value) {
    let id = payload["id"].as_str().unwrap_or_default();
    let title = payload["title"].as_str().unwrap_or_default();
    rename_thread(app, id, title);
}

fn delete(app: &AppHandle, payload: &Value) {
    let id = payload["id"].as_str().unwrap_or_default();
    let result = match delete_thread(app, id) {
        Ok(()) => json!({"ok": true, "id": id, "message": DELETED}),
        Err(error) => json!({"ok": false, "id": id, "message": error}),
    };
    emit(app, DELETED_EVENT, result);
    page(app, payload);
}
