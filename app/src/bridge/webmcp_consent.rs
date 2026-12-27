use agentic_core::approval::{ApprovalStore, host_of_url};
use agentic_core::mcp::webmcp::{
    CONSENT_HANDLER, Consent, consent_js, remember_site_consent, site_consent, webmcp_enabled,
};
use agentic_core::ui_text::{
    WEBMCP_ALLOW_BUTTON, WEBMCP_CONSENT_DETAIL, WEBMCP_CONSENT_PROMPT, WEBMCP_DENY_BUTTON,
    localize, render,
};
use gtk::prelude::{DialogExt, GtkWindowExt, MessageDialogExt, WidgetExt};
use gtk::{ButtonsType, DialogFlags, MessageDialog, MessageType, ResponseType};
use tauri::{AppHandle, Manager, Webview};
use webkit2gtk::{UserContentManagerExt, WebViewExt};

use crate::state::AppState;
use crate::window::MAIN_WINDOW;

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
    let host = host_of_url(&url);
    let prompt = render(WEBMCP_CONSENT_PROMPT, &[("host", &host)]);
    let dialog = MessageDialog::new(
        parent.as_ref(),
        DialogFlags::MODAL,
        MessageType::Question,
        ButtonsType::None,
        &prompt,
    );
    dialog.set_secondary_text(Some(localize(WEBMCP_CONSENT_DETAIL)));
    dialog.add_button(localize(WEBMCP_DENY_BUTTON), ResponseType::Reject);
    dialog.add_button(localize(WEBMCP_ALLOW_BUTTON), ResponseType::Accept);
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
