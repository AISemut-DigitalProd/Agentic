mod ai_log;
mod error_log;

pub(crate) use ai_log::path_error;
pub use ai_log::{ai_log_path, log_ai_error, with_ai_log_hint};
pub use error_log::{
    DEBUG_ENV, crash_log_path, debug_log, error_log_path, install_crash_hook, log_error,
    read_error_logs, set_log_dir,
};
