use serde_json::Value;
use tauri::AppHandle;

use super::{BLANK_URL, close_tab, open_tab, select_tab, show_tab_menu, tab_snapshot};

#[tauri::command]
pub async fn tab_new(app: AppHandle, url: Option<String>) -> Result<u64, String> {
    let url = url.filter(|u| !u.trim().is_empty());
    open_tab(&app, url.as_deref().unwrap_or(BLANK_URL)).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn tab_select(app: AppHandle, id: u64) -> Result<(), String> {
    select_tab(&app, id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn tab_close(app: AppHandle, id: u64) -> Result<(), String> {
    close_tab(&app, id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn tab_list(app: AppHandle) -> Value {
    tab_snapshot(&app)
}

#[tauri::command]
pub fn tab_menu(app: AppHandle, id: u64) -> Result<(), String> {
    show_tab_menu(&app, id).map_err(|e| e.to_string())
}
