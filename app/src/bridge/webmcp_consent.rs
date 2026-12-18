use agentic_core::approval::{ApprovalStore, host_of_url};
use agentic_core::mcp::webmcp::{
    CONSENT_HANDLER, Consent, consent_js, remember_site_consent, site_consent, webmcp_enabled,
};
use gtk::prelude::{DialogExt, GtkWindowExt, MessageDialogExt, WidgetExt};
use gtk::{ButtonsType, DialogFlags, MessageDialog, MessageType, ResponseType};
use tauri::{AppHandle, Manager, Webview};
use webkit2gtk::{UserContentManagerExt, WebViewExt};

use crate::state::AppState;
use crate::window::MAIN_WINDOW;

const CONSENT_DETAIL: &str = "This site can expose WebMCP tools. Only allow sites you trust.";
const DENY_BUTTON: &str = "Deny";
const ALLOW_BUTTON: &str = "Allow";

pub fn attach(webview: &Webview, app: AppHandle) {
    let page = webview.clone();
    let _ = webview.with_webview(move |platform| {
        let Some(manager) = platform.inner().user_content_manager() else {
            return;
        };
        manager.register_script_message_handler(CONSENT_HANDLER);
        manager.connect_script_message_received(Some(CONSENT_HANDLER), move |_, _| {
            decide(&app, &page);
        });
    });
}

pub fn site_tools_allowed(app: &AppHandle, url: &str) -> bool {
    site_consent(&approval_store(app), url, webmcp_enabled()) == Consent::Allowed
}

fn decide(app: &AppHandle, page: &Webview) {
    let Ok(url) = page.url() else {
        return;
    };
    let url = url.to_string();
    match site_consent(&approval_store(app), &url, webmcp_enabled()) {
        Consent::Allowed => answer_page(page, true),
        Consent::Denied => answer_page(page, false),
        Consent::Ask => ask_user(app, page.clone(), url),
    }
}

fn ask_user(app: &AppHandle, page: Webview, url: String) {
    let parent = app
        .get_window(MAIN_WINDOW)
        .and_then(|window| window.gtk_window().ok());
    let prompt = format!("Allow {} to register AI tools?", host_of_url(&url));
    let dialog = MessageDialog::new(
        parent.as_ref(),
        DialogFlags::MODAL,
        MessageType::Question,
        ButtonsType::None,
        &prompt,
    );
    dialog.set_secondary_text(Some(CONSENT_DETAIL));
    dialog.add_button(DENY_BUTTON, ResponseType::Reject);
    dialog.add_button(ALLOW_BUTTON, ResponseType::Accept);
    let app = app.clone();
    dialog.connect_response(move |dialog, response| {
        let allow = response == ResponseType::Accept;
        let _ = remember_site_consent(&approval_store(&app), &url, allow);
        answer_page(&page, allow);
        dialog.close();
    });
    dialog.show_all();
}

fn answer_page(page: &Webview, allow: bool) {
    let _ = page.eval(consent_js(allow));
}

fn approval_store(app: &AppHandle) -> ApprovalStore {
    ApprovalStore::at(app.state::<AppState>().paths.approvals_file())
}
