mod child_env;
mod fence;
mod injection;
mod redact;
mod screen;
mod threat_patterns;
mod threats;

pub use child_env::{app_env_names, inherited_child_env};
pub use fence::{fence_untrusted_content, unfence};
pub use injection::{
    append_injection_warning, detect_prompt_injection_signals, injection_log, injection_warning,
};
pub use redact::{mask_secret, redact_secrets};
pub use screen::{append_threat_warning, screen_memory_text};
pub use threats::{ScanScope, first_threat_message, scan_for_threats};

pub const PAGE_LABEL: &str = "page";
