use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::time::Instant;

use agentic_core::agent::{CompletionEvent, Observation};
use agentic_core::ui_text::{
    CANCEL_BUTTON, UPLOAD_ALLOW_BUTTON, UPLOAD_DETAILS, UPLOAD_PROMPT, localize, render,
};
use gtk::prelude::{DialogExt, GtkWindowExt, MessageDialogExt, WidgetExt};
use gtk::{ButtonsType, DialogFlags, MessageDialog, MessageType, ResponseType};
use tauri::{AppHandle, Manager, Url};

use crate::state::AppState;
use crate::tabs::agent_webview;
use crate::window::MAIN_WINDOW;

const APPROVED: &str = "File approved for the next picker on this page within 45 seconds.";
const CANCELLED: &str = "File selection was cancelled or the page changed.";

pub struct UploadRequest {
    pub app: AppHandle,
    pub completions: Sender<CompletionEvent>,
    pub path: PathBuf,
    pub url: Url,
}

pub fn ask_upload(request: UploadRequest) {
    let parent = request
        .app
        .get_window(MAIN_WINDOW)
        .and_then(|window| window.gtk_window().ok());
    let dialog = MessageDialog::new(
        parent.as_ref(),
        DialogFlags::MODAL,
        MessageType::Question,
        ButtonsType::None,
        localize(UPLOAD_PROMPT),
    );
    let path = request.path.display().to_string();
    let origin = request.url.origin().ascii_serialization();
    let details = render(UPLOAD_DETAILS, &[("path", &path), ("origin", &origin)]);
    dialog.set_secondary_text(Some(&details));
    dialog.add_button(localize(CANCEL_BUTTON), ResponseType::Cancel);
    dialog.add_button(localize(UPLOAD_ALLOW_BUTTON), ResponseType::Accept);
    dialog.connect_response(move |dialog, response| {
        let approved = response == ResponseType::Accept && stage(&request);
        let text = if approved { APPROVED } else { CANCELLED };
        let observation = Observation::new(text, Instant::now());
        let _ = request
            .completions
            .send(CompletionEvent::Observation(observation));
        dialog.close();
    });
    dialog.show_all();
}

fn stage(request: &UploadRequest) -> bool {
    let current = agent_webview(&request.app).and_then(|webview| webview.url().ok());
    if current.as_ref().map(Url::as_str) != Some(request.url.as_str()) {
        return false;
    }
    request.app.state::<AppState>().guards().queue_upload(
        request.path.clone(),
        request.url.to_string(),
        Instant::now(),
    );
    true
}
