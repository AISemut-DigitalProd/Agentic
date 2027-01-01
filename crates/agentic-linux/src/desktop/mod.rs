mod accessibility;
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
mod clipboard;
mod control;
#[cfg(target_os = "linux")]
mod input;
#[cfg(not(target_os = "linux"))]
mod input_fallback;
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
pub use keys::{UNKNOWN_KEY_HINT, char_keysym, key_keysym, modifier_keysyms};
pub use screen_report::{EMPTY_SCREEN_TEXT, SCREEN_TEXT_CHARS, ScreenView, screen_report};
pub use screenshot::{SCREENSHOT_DECLINED, capture_screen};
pub use session::{NO_SCREEN_STREAM, PERMISSION_DECLINED, RemoteSession, ScreenArea, open_session};
pub use snapshot_report::snapshot_report;
pub use token::{RESTORE_TOKEN_FILE, RestoreTokenStore};
