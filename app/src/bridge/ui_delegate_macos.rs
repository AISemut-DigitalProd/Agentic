use std::time::Instant;

use block2::DynBlock;
use objc2::rc::Retained;
use objc2::runtime::{Bool, ProtocolObject};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_foundation::{NSArray, NSObject, NSObjectProtocol, NSString, NSURL};
use objc2_web_kit::{WKFrameInfo, WKOpenPanelParameters, WKUIDelegate, WKWebView};
use tauri::{AppHandle, Manager, Webview};

use super::agent_page::{is_agent_page, record_event};
use crate::state::AppState;

const DIALOG_TEXT_CHARS: usize = 500;
const SELECTED: &str = "One approved file was selected.";
const CANCELLED: &str =
    "File picker cancelled. Stage a single user-approved file before opening the picker.";

pub struct Ivars {
    app: AppHandle,
    tab_id: u64,
    prev: Option<Retained<ProtocolObject<dyn WKUIDelegate>>>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    pub struct AgentUIDelegate;

    unsafe impl NSObjectProtocol for AgentUIDelegate {}

    unsafe impl WKUIDelegate for AgentUIDelegate {
        #[unsafe(method(webView:runJavaScriptAlertPanelWithMessage:initiatedByFrame:completionHandler:))]
        unsafe fn alert(
            &self,
            web_view: &WKWebView,
            message: &NSString,
            frame: &WKFrameInfo,
            completion_handler: &DynBlock<dyn Fn()>,
        ) {
            let ivars = self.ivars();
            if !is_agent_page(&ivars.app, ivars.tab_id) {
                if let Some(prev) = &ivars.prev {
                    unsafe {
                        prev.webView_runJavaScriptAlertPanelWithMessage_initiatedByFrame_completionHandler(
                            web_view,
                            message,
                            frame,
                            completion_handler,
                        );
                    }
                    return;
                }
                completion_handler.call(());
                return;
            }
            let text: String = message.to_string().chars().take(DIALOG_TEXT_CHARS).collect();
            record_event(&ivars.app, format!("Alert dialog auto-closed: {text}"));
            completion_handler.call(());
        }

        #[unsafe(method(webView:runJavaScriptConfirmPanelWithMessage:initiatedByFrame:completionHandler:))]
        unsafe fn confirm(
            &self,
            web_view: &WKWebView,
            message: &NSString,
            frame: &WKFrameInfo,
            completion_handler: &DynBlock<dyn Fn(Bool)>,
        ) {
            let ivars = self.ivars();
            if !is_agent_page(&ivars.app, ivars.tab_id) {
                if let Some(prev) = &ivars.prev {
                    unsafe {
                        prev.webView_runJavaScriptConfirmPanelWithMessage_initiatedByFrame_completionHandler(
                            web_view,
                            message,
                            frame,
                            completion_handler,
                        );
                    }
                    return;
                }
                completion_handler.call((Bool::NO,));
                return;
            }
            let text: String = message.to_string().chars().take(DIALOG_TEXT_CHARS).collect();
            let accept = take_confirm(&ivars.app);
            let event = format!("Confirm dialog '{text}' answered {}", answer_label(accept));
            record_event(&ivars.app, event);
            completion_handler.call((Bool::new(accept),));
        }

        #[unsafe(method(webView:runJavaScriptTextInputPanelWithPrompt:defaultText:initiatedByFrame:completionHandler:))]
        unsafe fn prompt(
            &self,
            web_view: &WKWebView,
            prompt: &NSString,
            default_text: Option<&NSString>,
            frame: &WKFrameInfo,
            completion_handler: &DynBlock<dyn Fn(*mut NSString)>,
        ) {
            let ivars = self.ivars();
            if !is_agent_page(&ivars.app, ivars.tab_id) {
                if let Some(prev) = &ivars.prev {
                    unsafe {
                        prev.webView_runJavaScriptTextInputPanelWithPrompt_defaultText_initiatedByFrame_completionHandler(
                            web_view,
                            prompt,
                            default_text,
                            frame,
                            completion_handler,
                        );
                    }
                    return;
                }
                completion_handler.call((std::ptr::null_mut(),));
                return;
            }
            let text: String = prompt.to_string().chars().take(DIALOG_TEXT_CHARS).collect();
            let accept = take_confirm(&ivars.app);
            let event = format!("Prompt dialog '{text}' answered {}", answer_label(accept));
            record_event(&ivars.app, event);
            if accept {
                let fallback = default_text
                    .map(NSString::to_string)
                    .unwrap_or_default();
                let value = NSString::from_str(&fallback);
                let ptr = Retained::as_ptr(&value) as *mut NSString;
                completion_handler.call((ptr,));
            } else {
                completion_handler.call((std::ptr::null_mut(),));
            }
        }

        #[unsafe(method(webView:runOpenPanelWithParameters:initiatedByFrame:completionHandler:))]
        unsafe fn open_panel(
            &self,
            web_view: &WKWebView,
            parameters: &WKOpenPanelParameters,
            frame: &WKFrameInfo,
            completion_handler: &DynBlock<dyn Fn(*mut NSArray<NSURL>)>,
        ) {
            let ivars = self.ivars();
            if !is_agent_page(&ivars.app, ivars.tab_id) {
                if let Some(prev) = &ivars.prev {
                    unsafe {
                        prev.webView_runOpenPanelWithParameters_initiatedByFrame_completionHandler(
                            web_view,
                            parameters,
                            frame,
                            completion_handler,
                        );
                    }
                    return;
                }
                completion_handler.call((std::ptr::null_mut(),));
                return;
            }
            let document = unsafe { web_view.URL() }
                .and_then(|url| url.absoluteString())
                .map(|s| s.to_string())
                .unwrap_or_default();
            let staged = ivars
                .app
                .state::<AppState>()
                .guards()
                .take_upload(&document, Instant::now());
            match staged {
                Some(path) => {
                    let ns_path = NSString::from_str(&path.to_string_lossy());
                    let file_url = NSURL::fileURLWithPath(&ns_path);
                    let list = NSArray::from_retained_slice(&[file_url]);
                    record_event(&ivars.app, SELECTED.into());
                    let ptr = Retained::as_ptr(&list) as *mut NSArray<NSURL>;
                    completion_handler.call((ptr,));
                }
                None => {
                    record_event(&ivars.app, CANCELLED.into());
                    completion_handler.call((std::ptr::null_mut(),));
                }
            }
        }
    }
);

pub fn attach(webview: &Webview, app: AppHandle, tab_id: u64) {
    let _ = webview.with_webview(move |platform| unsafe {
        let mtm = MainThreadMarker::new_unchecked();
        let view = &*(platform.inner() as *const WKWebView);
        let prev = view.UIDelegate();
        let this = AgentUIDelegate::alloc(mtm).set_ivars(Ivars { app, tab_id, prev });
        let delegate: Retained<AgentUIDelegate> = msg_send![super(this), init];
        let proto: &ProtocolObject<dyn WKUIDelegate> = ProtocolObject::from_ref(&*delegate);
        view.setUIDelegate(Some(proto));
        std::mem::forget(delegate);
    });
}

fn take_confirm(app: &AppHandle) -> bool {
    app.state::<AppState>()
        .guards()
        .take_confirm(Instant::now())
}

fn answer_label(accept: bool) -> &'static str {
    if accept { "OK" } else { "Cancel" }
}
