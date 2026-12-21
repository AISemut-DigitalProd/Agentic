use std::fmt;
use std::path::{Path, PathBuf};

use super::error_log::{append_line, log_dir};

const AI_LOG_SUBDIR: &str = "logs";
const AI_LOG_FILE: &str = "agentic-ai.log";
const AI_LOG_MAX_CHARS: usize = 4000;
const LINE_BREAK: char = '\n';

pub fn ai_log_path() -> Option<PathBuf> {
    log_dir().map(|dir| dir.join(AI_LOG_SUBDIR).join(AI_LOG_FILE))
}

pub fn log_ai_error(stage: &str, detail: &str) {
    if let Some(path) = ai_log_path() {
        append_line(&path, stage, &clean_detail(detail));
    }
}

pub(crate) fn path_error(path: &Path, error: impl fmt::Display) -> String {
    format!("{}: {error}", path.display())
}

pub fn with_ai_log_hint(message: &str) -> String {
    match ai_log_path() {
        Some(path) => format!("{message} (log: {})", path.display()),
        None => message.to_string(),
    }
}

fn clean_detail(detail: &str) -> String {
    detail
        .chars()
        .filter(|c| !c.is_control() || *c == LINE_BREAK)
        .take(AI_LOG_MAX_CHARS)
        .collect()
}
