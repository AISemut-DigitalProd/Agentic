use tauri::webview::PageLoadEvent;
use tauri::{
    AppHandle, Manager, PhysicalPosition, PhysicalSize, Url, Webview, WebviewBuilder, WebviewUrl,
};

use crate::bridge::{WEBMCP_JS, dialog, upload};
use crate::state::AppState;
use crate::window::layout::PanelMode;
use crate::window::{MAIN_WINDOW, TAB_LABEL_PREFIX, current_layout};

pub fn tab_label(id: u64) -> String {
    format!("{TAB_LABEL_PREFIX}{id}")
}

pub fn tab_id_of(label: &str) -> Option<u64> {
    label.strip_prefix(TAB_LABEL_PREFIX)?.parse().ok()
}

pub fn create_tab_webview(app: &AppHandle, id: u64, url: &str) -> tauri::Result<Webview> {
    let window = app
        .get_window(MAIN_WINDOW)
        .ok_or(tauri::Error::WindowNotFound)?;
    let parsed = Url::parse(url).map_err(tauri::Error::InvalidUrl)?;
    let builder = WebviewBuilder::new(tab_label(id), WebviewUrl::External(parsed))
        .initialization_script(WEBMCP_JS)
        .on_page_load(|webview, payload| {
            if payload.event() == PageLoadEvent::Finished {
                record_page(&webview, Some(payload.url().as_str()), None);
            }
        })
        .on_document_title_changed(|webview, title| record_page(&webview, None, Some(&title)));
    let mode = app.state::<AppState>().panel_mode();
    let page = current_layout(&window, mode)?.page;
    let webview = window.add_child(
        builder,
        PhysicalPosition::new(page.x, page.y),
        PhysicalSize::new(page.w, page.h),
    )?;
    dialog::attach(&webview, app.clone(), id);
    upload::attach(&webview, app.clone(), id);
    Ok(webview)
}

pub fn show_only_active(app: &AppHandle) -> tauri::Result<()> {
    let state = app.state::<AppState>();
    let full = state.panel_mode() == PanelMode::Full;
    let active = state.registry().active().map(|tab| tab.id);
    for (label, webview) in app.webviews() {
        let Some(id) = tab_id_of(&label) else {
            continue;
        };
        if !full && Some(id) == active {
            webview.show()?;
        } else {
            webview.hide()?;
        }
    }
    Ok(())
}

pub fn active_webview(app: &AppHandle) -> Option<Webview> {
    let id = app.state::<AppState>().registry().active()?.id;
    app.get_webview(&tab_label(id))
}

fn record_page(webview: &Webview, url: Option<&str>, title: Option<&str>) {
    let Some(id) = tab_id_of(webview.label()) else {
        return;
    };
    let app = webview.app_handle();
    app.state::<AppState>().registry().update(id, url, title);
    let _ = super::tabs_changed(app);
}
