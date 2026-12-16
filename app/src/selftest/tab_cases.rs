use tauri::AppHandle;

use super::Report;
use crate::tabs::{BLANK_URL, active_webview, close_tab, open_tab, tab_label};

pub async fn run(app: &AppHandle, report: &mut Report) {
    report.record(
        "tabs_close_active_selects_left",
        close_active_selects_left(app),
    );
}

fn close_active_selects_left(app: &AppHandle) -> Result<(), String> {
    let first = active_id(app)?;
    let second = open_tab(app, BLANK_URL).map_err(|e| e.to_string())?;
    let third = open_tab(app, BLANK_URL).map_err(|e| e.to_string())?;
    expect_active(app, third)?;
    close_tab(app, third).map_err(|e| e.to_string())?;
    expect_active(app, second)?;
    close_tab(app, second).map_err(|e| e.to_string())?;
    expect_active(app, first)
}

fn active_id(app: &AppHandle) -> Result<u64, String> {
    let webview = active_webview(app).ok_or("no active tab")?;
    crate::tabs::tab_id_of(webview.label()).ok_or_else(|| "bad tab label".to_string())
}

fn expect_active(app: &AppHandle, id: u64) -> Result<(), String> {
    let label = active_webview(app).map(|w| w.label().to_string());
    if label.as_deref() == Some(tab_label(id).as_str()) {
        return Ok(());
    }
    Err(format!("expected {} active, got {label:?}", tab_label(id)))
}
