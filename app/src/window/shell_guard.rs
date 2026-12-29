use tauri::Webview;

use super::{AGENT_LABEL, TAB_STRIP_LABEL};

const SHELL_LABELS: [&str; 2] = [TAB_STRIP_LABEL, AGENT_LABEL];
pub const FOREIGN_CALLER_ERROR: &str = "This command is only available to the app's own panels.";

pub fn is_shell(webview: &Webview) -> bool {
    SHELL_LABELS.contains(&webview.label())
}

pub fn require_shell(webview: &Webview) -> Result<(), String> {
    if is_shell(webview) {
        Ok(())
    } else {
        Err(FOREIGN_CALLER_ERROR.to_string())
    }
}
