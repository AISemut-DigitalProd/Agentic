use agentic_core::approval::{ApprovalStore, host_of_url};
use agentic_core::mcp::webmcp::{
    CONSENT_HANDLER, Consent, consent_js, remember_site_consent, site_consent, webmcp_enabled,
};
use agentic_core::ui_text::{
    WEBMCP_ALLOW_BUTTON, WEBMCP_CONSENT_DETAIL, WEBMCP_CONSENT_PROMPT, WEBMCP_DENY_BUTTON,
    localize, render,
};
#[cfg(target_os = "linux")]
use gtk::prelude::{DialogExt, GtkWindowExt, MessageDialogExt, WidgetExt};
#[cfg(target_os = "linux")]
use gtk::{ButtonsType, DialogFlags, MessageDialog, MessageType, ResponseType};
use tauri::{AppHandle, Manager, Webview};
#[cfg(target_os = "linux")]
use webkit2gtk::{UserContentManagerExt, WebViewExt};

use crate::state::AppState;
#[cfg(target_os = "linux")]
use crate::window::MAIN_WINDOW;

#[cfg(target_os = "linux")]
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

#[cfg(target_os = "macos")]
pub fn attach(webview: &Webview, app: AppHandle) {
    use objc2::runtime::ProtocolObject;
    use objc2_foundation::NSString;
    use objc2_web_kit::{WKScriptMessageHandler, WKUserContentController};

    let page = webview.clone();
    let _ = webview.with_webview(move |platform| {
        let mtm = unsafe { objc2::MainThreadMarker::new_unchecked() };
        let handler = macos::ConsentHandler::new(mtm, app, page);
        let name = NSString::from_str(CONSENT_HANDLER);
        unsafe {
            let controller = &*(platform.controller() as *const WKUserContentController);
            let proto: &ProtocolObject<dyn WKScriptMessageHandler> =
                ProtocolObject::from_ref(&*handler);
            controller.addScriptMessageHandler_name(proto, &name);
        }
        std::mem::forget(handler);
    });
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub fn attach(_webview: &Webview, _app: AppHandle) {}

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

#[cfg(target_os = "linux")]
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

#[cfg(target_os = "macos")]
fn ask_user(app: &AppHandle, page: Webview, url: String) {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSAlert, NSAlertFirstButtonReturn, NSAlertStyle};
    use objc2_foundation::NSString;

    let allow = MainThreadMarker::new().is_some_and(|mtm| {
        let host = host_of_url(&url);
        let prompt = render(WEBMCP_CONSENT_PROMPT, &[("host", &host)]);
        let alert = NSAlert::new(mtm);
        alert.setAlertStyle(NSAlertStyle::Informational);
        alert.setMessageText(&NSString::from_str(&prompt));
        alert.setInformativeText(&NSString::from_str(localize(WEBMCP_CONSENT_DETAIL)));
        alert.addButtonWithTitle(&NSString::from_str(localize(WEBMCP_ALLOW_BUTTON)));
        alert.addButtonWithTitle(&NSString::from_str(localize(WEBMCP_DENY_BUTTON)));
        alert.runModal() == NSAlertFirstButtonReturn
    });
    let _ = remember_site_consent(&approval_store(app), &url, allow);
    answer_page(&page, allow);
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn ask_user(_app: &AppHandle, page: Webview, _url: String) {
    answer_page(&page, false);
}

fn answer_page(page: &Webview, allow: bool) {
    let _ = page.eval(consent_js(allow));
}

fn approval_store(app: &AppHandle) -> ApprovalStore {
    ApprovalStore::at(app.state::<AppState>().paths.approvals_file())
}

#[cfg(target_os = "macos")]
mod macos {
    use objc2::rc::Retained;
    use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
    use objc2_foundation::{NSObject, NSObjectProtocol};
    use objc2_web_kit::{WKScriptMessage, WKScriptMessageHandler, WKUserContentController};
    use tauri::{AppHandle, Webview};

    pub struct Ivars {
        app: AppHandle,
        page: Webview,
    }

    define_class!(
        #[unsafe(super(NSObject))]
        #[thread_kind = MainThreadOnly]
        #[ivars = Ivars]
        pub struct ConsentHandler;

        unsafe impl NSObjectProtocol for ConsentHandler {}

        unsafe impl WKScriptMessageHandler for ConsentHandler {
            #[unsafe(method(userContentController:didReceiveScriptMessage:))]
            fn did_receive(
                &self,
                _controller: &WKUserContentController,
                _message: &WKScriptMessage,
            ) {
                super::decide(&self.ivars().app, &self.ivars().page);
            }
        }
    );

    impl ConsentHandler {
        pub fn new(mtm: MainThreadMarker, app: AppHandle, page: Webview) -> Retained<Self> {
            let this = Self::alloc(mtm).set_ivars(Ivars { app, page });
            unsafe { msg_send![super(this), init] }
        }
    }
}
