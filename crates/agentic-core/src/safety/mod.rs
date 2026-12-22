mod fence;
mod injection;
mod redact;
mod threat_patterns;
mod threats;

pub use fence::{fence_untrusted_content, unfence};
pub use injection::{
    append_injection_warning, detect_prompt_injection_signals, injection_log, injection_warning,
};
pub use redact::{mask_secret, redact_secrets};
pub use threats::{ScanScope, first_threat_message, scan_for_threats};

pub const PAGE_LABEL: &str = "page";
