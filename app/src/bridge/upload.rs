#[cfg(target_os = "linux")]
use std::time::Instant;

#[cfg(target_os = "linux")]
use tauri::Manager;
use tauri::{AppHandle, Webview};
#[cfg(target_os = "linux")]
use webkit2gtk::{FileChooserRequest, FileChooserRequestExt, WebView, WebViewExt};

#[cfg(target_os = "linux")]
use super::agent_page::{is_agent_page, record_event};
#[cfg(target_os = "linux")]
use crate::state::AppState;

#[cfg(target_os = "linux")]
const SELECTED: &str = "One approved file was selected.";
#[cfg(target_os = "linux")]
const CANCELLED: &str =
    "File picker cancelled. Stage a single user-approved file before opening the picker.";

#[cfg(target_os = "linux")]
pub fn attach(webview: &Webview, app: AppHandle, tab_id: u64) {
    let _ = webview.with_webview(move |platform| {
        platform
            .inner()
            .connect_run_file_chooser(move |view, request| choose(&app, tab_id, view, request));
    });
}

#[cfg(not(target_os = "linux"))]
pub fn attach(_webview: &Webview, _app: AppHandle, _tab_id: u64) {}

#[cfg(target_os = "linux")]
fn choose(app: &AppHandle, tab_id: u64, view: &WebView, request: &FileChooserRequest) -> bool {
    if !is_agent_page(app, tab_id) {
        return false;
    }
    let document = view.uri().unwrap_or_default();
    let staged = app
        .state::<AppState>()
        .guards()
        .take_upload(&document, Instant::now());
    match staged {
        Some(path) => {
            request.select_files(&[path.to_string_lossy().as_ref()]);
            record_event(app, SELECTED.into());
        }
        None => {
            request.cancel();
            record_event(app, CANCELLED.into());
        }
    }
    true
}
