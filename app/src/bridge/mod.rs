mod action_js;
mod agent_page;
mod browser;
mod context_js;
pub mod dialog;
mod eval;
mod eval_async;
mod print_pdf;
pub mod recorder;
mod recorder_follow;
mod snapshot_image;
mod snapshot_text;
pub mod upload;
#[cfg(target_os = "macos")]
mod ui_delegate_macos;
pub mod webmcp_consent;

pub use action_js::{ACTION_TPL, JS_ACTIONS, action_js};
pub use agent_page::intercepts;
pub use browser::WebviewBrowser;
pub use context_js::CONTEXT_JS;
pub use eval::{EVAL_TIMED_OUT, EVAL_TIMEOUT, eval, eval_with_timeout};
pub use eval_async::eval_async;
pub use print_pdf::print_pdf;
pub use recorder_follow::{follow_navigation, resume_after_load};
pub use snapshot_image::{snapshot_jpeg, snapshot_png};
pub use snapshot_text::snapshot_text_js;

pub const WEBMCP_JS: &str = include_str!("../../assets/js/webmcp.js");
pub const DIAGNOSTICS_JS: &str = include_str!("../../assets/js/diagnostics.js");
