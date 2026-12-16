mod fence;
mod injection;

pub use fence::{fence_untrusted_content, unfence};
pub use injection::{
    append_injection_warning, detect_prompt_injection_signals, injection_log, injection_warning,
};

pub const PAGE_LABEL: &str = "page";
