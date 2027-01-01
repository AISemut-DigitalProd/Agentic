mod agent_view;
pub mod commands;
mod menu;
pub mod parental;
mod topics;
mod views;
mod visits;

use agentic_core::tabs::{decorate_session, normalize_browser_input};
use serde_json::{Value, json};
use tauri::{AppHandle, Emitter, Manager};

pub use agent_view::{agent_webview, pin_agent_tab, pin_agent_to_active, unpin_closed_tab};
pub use menu::show_tab_menu;
pub use topics::{install_topic_labeler, request_topic};
pub use views::{active_webview, show_only_active, tab_id_of, tab_label};

use crate::state::AppState;
use crate::window::TAB_STRIP_LABEL;
use crate::window::layout::PanelMode;
use topics::topic_labels;
use views::{
    create_tab_webview, go_back_webview, go_forward_webview, go_home_webview, navigate_tab_webview,
    reload_tab_webview,
};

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

pub fn rename_tab(app: &AppHandle, id: u64, title: Option<&str>) -> tauri::Result<()> {
    if app.state::<AppState>().registry().rename(id, title) {
        tabs_changed(app)?;
    }
    Ok(())
}

pub fn navigate_tab(app: &AppHandle, id: u64, raw: &str) -> tauri::Result<()> {
    let Some(target) = normalize_browser_input(raw) else {
        return Ok(());
    };
    if target == BLANK_URL {
        return home_tab(app, id);
    }
    app.state::<AppState>()
        .registry()
        .update(id, Some(&target), None);
    navigate_tab_webview(app, id, &target)?;
    tabs_changed(app)
}

pub fn home_tab(app: &AppHandle, id: u64) -> tauri::Result<()> {
    app.state::<AppState>()
        .registry()
        .update(id, Some(BLANK_URL), Some(NEW_TAB_TITLE));
    go_home_webview(app, id)?;
    tabs_changed(app)
}

pub fn go_back_tab(app: &AppHandle, id: u64) -> tauri::Result<()> {
    go_back_webview(app, id)
}

pub fn go_forward_tab(app: &AppHandle, id: u64) -> tauri::Result<()> {
    go_forward_webview(app, id)
}

pub fn reload_tab(app: &AppHandle, id: u64) -> tauri::Result<()> {
    reload_tab_webview(app, id)
}

pub fn open_start_tab(app: &AppHandle) -> tauri::Result<()> {
    open_tab(app, BLANK_URL)?;
    Ok(())
}

pub fn tab_snapshot(app: &AppHandle) -> Value {
    let session = app.state::<AppState>().registry().to_session();
    let mut decorated = decorate_session(session, &topic_labels(app));
    let mode = match app.state::<AppState>().panel_mode() {
        PanelMode::Full => "full",
        PanelMode::Split => "split",
        PanelMode::Side => "side",
        PanelMode::Ide => "ide",
    };
    if let Some(obj) = decorated.as_object_mut() {
        obj.insert("mode".into(), json!(mode));
    }
    decorated
}

pub(crate) fn tabs_changed(app: &AppHandle) -> tauri::Result<()> {
    app.state::<AppState>().persist_session()?;
    app.emit_to(TAB_STRIP_LABEL, TABS_CHANGED_EVENT, tab_snapshot(app))
}
