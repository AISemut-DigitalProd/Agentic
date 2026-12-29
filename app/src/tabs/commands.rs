use serde_json::Value;
use tauri::{AppHandle, Webview};

use crate::window::shell_guard::require_shell;

use super::{BLANK_URL, close_tab, open_tab, select_tab, show_tab_menu, tab_snapshot};

#[tauri::command]
pub async fn tab_new(app: AppHandle, webview: Webview, url: Option<String>) -> Result<u64, String> {
    require_shell(&webview)?;
    let url = url.filter(|u| !u.trim().is_empty());
    open_tab(&app, url.as_deref().unwrap_or(BLANK_URL)).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn tab_select(app: AppHandle, webview: Webview, id: u64) -> Result<(), String> {
    require_shell(&webview)?;
    select_tab(&app, id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn tab_close(app: AppHandle, webview: Webview, id: u64) -> Result<(), String> {
    require_shell(&webview)?;
    close_tab(&app, id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn tab_list(app: AppHandle, webview: Webview) -> Result<Value, String> {
    require_shell(&webview)?;
    Ok(tab_snapshot(&app))
}

#[tauri::command]
pub fn tab_menu(app: AppHandle, webview: Webview, id: u64) -> Result<(), String> {
    require_shell(&webview)?;
    show_tab_menu(&app, id).map_err(|e| e.to_string())
}
