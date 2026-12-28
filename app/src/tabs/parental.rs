use agentic_core::parental::NavigationVerdict;
use serde_json::{Value, json};
use tauri::{AppHandle, Manager, Url, Webview};

use super::{BLANK_URL, tab_label};
use crate::agent_host::ops_parental::emit_blocked;
use crate::bridge::{eval, snapshot_text_js};
use crate::state::AppState;

const NAVIGATION_KIND: &str = "navigation";
const PAGE_KIND: &str = "page";
const TEXT_KEY: &str = "text";

pub fn navigation_allowed(app: &AppHandle, tab_id: u64, url: &Url) -> bool {
    let service = &app.state::<AppState>().parental;
    match service.check_navigation(url.as_str()) {
        NavigationVerdict::Allow => true,
        NavigationVerdict::Redirect(safe_url) => {
            redirect(app, tab_id, &safe_url);
            false
        }
        NavigationVerdict::Deny {
            message,
            request_id,
        } => {
            let detail = json!({"url": url.as_str(), "requestId": request_id});
            emit_blocked(app, NAVIGATION_KIND, &message, detail);
            false
        }
    }
}

pub fn guard_loaded_page(webview: &Webview) {
    let app = webview.app_handle();
    if !app.state::<AppState>().parental.child_active() {
        return;
    }
    let webview = webview.clone();
    tauri::async_runtime::spawn(async move { scan_page(&webview).await });
}

fn redirect(app: &AppHandle, tab_id: u64, target: &str) {
    let Ok(parsed) = Url::parse(target) else {
        return;
    };
    let Some(webview) = app.get_webview(&tab_label(tab_id)) else {
        return;
    };
    tauri::async_runtime::spawn(async move {
        let _ = webview.navigate(parsed);
    });
}

async fn scan_page(webview: &Webview) {
    let Ok(Value::String(payload)) = eval(webview, &snapshot_text_js()).await else {
        return;
    };
    let Ok(snapshot) = serde_json::from_str::<Value>(&payload) else {
        return;
    };
    let text = snapshot[TEXT_KEY].as_str().unwrap_or_default();
    let app = webview.app_handle();
    let Err(message) = app.state::<AppState>().parental.check_page_text(text) else {
        return;
    };
    if let Ok(blank) = Url::parse(BLANK_URL) {
        let _ = webview.navigate(blank);
    }
    emit_blocked(app, PAGE_KIND, &message, json!({}));
}
