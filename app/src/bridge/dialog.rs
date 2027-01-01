#[cfg(target_os = "linux")]
use std::time::Instant;

#[cfg(target_os = "linux")]
use tauri::Manager;
use tauri::{AppHandle, Webview};
#[cfg(target_os = "linux")]
use webkit2gtk::{ScriptDialog, ScriptDialogType, WebViewExt};

#[cfg(target_os = "linux")]
use super::agent_page::{is_agent_page, record_event};
#[cfg(target_os = "linux")]
use crate::state::AppState;

#[cfg(target_os = "linux")]
const DIALOG_TEXT_CHARS: usize = 500;

#[cfg(target_os = "linux")]
pub fn attach(webview: &Webview, app: AppHandle, tab_id: u64) {
    let _ = webview.with_webview(move |platform| {
        platform
            .inner()
            .connect_script_dialog(move |_view, dialog| answer(&app, tab_id, dialog));
    });
}

#[cfg(target_os = "macos")]
pub fn attach(webview: &Webview, app: AppHandle, tab_id: u64) {
    super::ui_delegate_macos::attach(webview, app, tab_id);
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub fn attach(_webview: &Webview, _app: AppHandle, _tab_id: u64) {}

#[cfg(target_os = "linux")]
fn answer(app: &AppHandle, tab_id: u64, dialog: &ScriptDialog) -> bool {
    if !is_agent_page(app, tab_id) {
        return false;
    }
    let text: String = dialog
        .message()
        .unwrap_or_default()
        .chars()
        .take(DIALOG_TEXT_CHARS)
        .collect();
    let event = match dialog.dialog_type() {
        ScriptDialogType::Alert => format!("Alert dialog auto-closed: {text}"),
        ScriptDialogType::Confirm => {
            let accept = take_confirm(app);
            dialog.confirm_set_confirmed(accept);
            format!("Confirm dialog '{text}' answered {}", answer_label(accept))
        }
        ScriptDialogType::Prompt => {
            let accept = take_confirm(app);
            if accept {
                let default_text = dialog.prompt_get_default_text().unwrap_or_default();
                dialog.prompt_set_text(&default_text);
            }
            format!("Prompt dialog '{text}' answered {}", answer_label(accept))
        }
        _ => return false,
    };
    record_event(app, event);
    true
}

#[cfg(target_os = "linux")]
fn take_confirm(app: &AppHandle) -> bool {
    app.state::<AppState>()
        .guards()
        .take_confirm(Instant::now())
}

#[cfg(target_os = "linux")]
fn answer_label(accept: bool) -> &'static str {
    if accept { "OK" } else { "Cancel" }
}
