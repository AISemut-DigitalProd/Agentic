pub mod commands;
mod views;

use serde_json::Value;
use tauri::{AppHandle, Emitter, Manager};

pub use views::{active_webview, show_only_active, tab_id_of, tab_label};

use crate::state::AppState;
use crate::window::TAB_STRIP_LABEL;
use views::create_tab_webview;

pub const BLANK_URL: &str = "about:blank";
pub const NEW_TAB_TITLE: &str = "New Tab";
const TABS_CHANGED_EVENT: &str = "tabsChanged";

pub fn open_tab(app: &AppHandle, url: &str) -> tauri::Result<u64> {
    let id = app.state::<AppState>().registry().open(url, NEW_TAB_TITLE);
    if let Err(error) = create_tab_webview(app, id, url) {
        app.state::<AppState>().registry().close(id);
        return Err(error);
    }
    show_only_active(app)?;
    tabs_changed(app)?;
    Ok(id)
}

pub fn select_tab(app: &AppHandle, id: u64) -> tauri::Result<()> {
    if app.state::<AppState>().registry().select(id) {
        show_only_active(app)?;
        tabs_changed(app)?;
    }
    Ok(())
}

pub fn close_tab(app: &AppHandle, id: u64) -> tauri::Result<()> {
    app.state::<AppState>().registry().close(id);
    if let Some(webview) = app.get_webview(&tab_label(id)) {
        webview.close()?;
    }
    show_only_active(app)?;
    tabs_changed(app)
}

pub fn restore_tabs(app: &AppHandle) -> tauri::Result<()> {
    let tabs = app.state::<AppState>().registry().tabs().to_vec();
    if tabs.is_empty() {
        open_tab(app, BLANK_URL)?;
        return Ok(());
    }
    for tab in tabs {
        create_tab_webview(app, tab.id, &tab.url)?;
    }
    show_only_active(app)?;
    tabs_changed(app)
}

pub fn tab_snapshot(app: &AppHandle) -> Value {
    app.state::<AppState>().registry().to_session()
}

pub(crate) fn tabs_changed(app: &AppHandle) -> tauri::Result<()> {
    app.state::<AppState>().persist_session()?;
    app.emit_to(TAB_STRIP_LABEL, TABS_CHANGED_EVENT, tab_snapshot(app))
}
