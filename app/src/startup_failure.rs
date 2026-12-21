use agentic_core::diagnostics::log_ai_error;
use gtk::prelude::*;

const STARTUP_FAILURE_EXIT_CODE: i32 = 1;
const STARTUP_LOG_STAGE: &str = "startup";
const DIALOG_TITLE: &str = "AISemut Agentic could not start";

pub fn report_and_exit(error: &tauri::Error) -> ! {
    let detail = error.to_string();
    log_ai_error(STARTUP_LOG_STAGE, &detail);
    eprintln!("{DIALOG_TITLE}: {detail}");
    show_error_dialog(&detail);
    std::process::exit(STARTUP_FAILURE_EXIT_CODE)
}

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
