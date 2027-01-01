use agentic_core::diagnostics::log_ai_error;
#[cfg(target_os = "linux")]
use gtk::prelude::*;

const STARTUP_FAILURE_EXIT_CODE: i32 = 1;
const STARTUP_LOG_STAGE: &str = "startup";
const DIALOG_TITLE: &str = "MochiAgent could not start";

pub fn report_and_exit(error: &tauri::Error) -> ! {
    let detail = error.to_string();
    log_ai_error(STARTUP_LOG_STAGE, &detail);
    eprintln!("{DIALOG_TITLE}: {detail}");
    show_error_dialog(&detail);
    std::process::exit(STARTUP_FAILURE_EXIT_CODE)
}

#[cfg(target_os = "linux")]
fn show_error_dialog(detail: &str) {
    if gtk::init().is_err() {
        return;
    }
    let dialog = gtk::MessageDialog::new(
        None::<&gtk::Window>,
        gtk::DialogFlags::MODAL,
        gtk::MessageType::Error,
        gtk::ButtonsType::Close,
        detail,
    );
    dialog.set_title(DIALOG_TITLE);
    dialog.run();
    dialog.close();
}

#[cfg(target_os = "macos")]
fn show_error_dialog(detail: &str) {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSAlert, NSAlertStyle};
    use objc2_foundation::NSString;

    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let alert = NSAlert::new(mtm);
    alert.setAlertStyle(NSAlertStyle::Critical);
    alert.setMessageText(&NSString::from_str(DIALOG_TITLE));
    alert.setInformativeText(&NSString::from_str(detail));
    alert.addButtonWithTitle(&NSString::from_str("Close"));
    alert.runModal();
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn show_error_dialog(_detail: &str) {}
