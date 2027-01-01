mod accessibility;
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
mod clipboard;
mod control;
#[cfg(target_os = "linux")]
mod input;
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
mod input_fallback;
#[cfg(target_os = "macos")]
mod input_macos;
mod keys;
mod screen_report;
mod screenshot;
mod session;
mod snapshot_report;
mod token;

pub use accessibility::{
    ATSPI_UNAVAILABLE, AccessibilityPort, AtspiShell, Mark, MarkStore, SOURCE_ATSPI, SOURCE_SCREEN,
    STALE_MARKS, UiElement, desktop_marks, render_marks, screen_marks, tree_marks,
};
pub use control::DesktopControl;
#[cfg(target_os = "macos")]
pub use input_macos::macos_permissions;
#[cfg(not(target_os = "macos"))]
pub fn macos_permissions() -> (bool, bool) {
    (true, true)
}
pub use keys::{UNKNOWN_KEY_HINT, char_keysym, key_keysym, modifier_keysyms};
pub use screen_report::{EMPTY_SCREEN_TEXT, SCREEN_TEXT_CHARS, ScreenView, screen_report};
pub use screenshot::{SCREENSHOT_DECLINED, capture_screen};
pub use session::{NO_SCREEN_STREAM, PERMISSION_DECLINED, RemoteSession, ScreenArea, open_session};
pub use snapshot_report::snapshot_report;
pub use token::{RESTORE_TOKEN_FILE, RestoreTokenStore};
