use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::panic;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::checkpoint::unix_seconds;
use crate::settings::{create_private_dir, write_private};
use crate::usage::{civil_date, clock_time};

pub const DEBUG_ENV: &str = "AGENTIC_DEBUG";
const ERROR_LOG_FILE: &str = "errors.log";
const CRASH_LOG_FILE: &str = "crash.log";
const LOG_MAX_BYTES: u64 = 256 * 1024;
const LOG_KEEP_BYTES: usize = 128 * 1024;
const LOG_FILE_MODE: u32 = 0o600;
const CRASH_SOURCE: &str = "panic";
const DEBUG_SOURCE: &str = "debug";
const CRASH_DIVIDER: &str = "── crash.log ──";

static LOG_DIR: OnceLock<PathBuf> = OnceLock::new();

pub fn set_log_dir(dir: &Path) {
    LOG_DIR.set(dir.to_path_buf()).ok();
}

pub(super) fn log_dir() -> Option<&'static PathBuf> {
    LOG_DIR.get()
}

pub fn error_log_path() -> Option<PathBuf> {
    log_dir().map(|dir| dir.join(ERROR_LOG_FILE))
}

pub fn crash_log_path() -> Option<PathBuf> {
    log_dir().map(|dir| dir.join(CRASH_LOG_FILE))
}

pub fn log_error(source: &str, message: &str) {
    if let Some(path) = error_log_path() {
        append_line(&path, source, message);
    }
}

pub fn debug_log(message: &str) {
    if std::env::var_os(DEBUG_ENV).is_none() {
        return;
    }
    eprintln!("[{DEBUG_SOURCE}] {message}");
    log_error(DEBUG_SOURCE, message);
}

pub fn install_crash_hook() {
    let previous = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        if let Some(path) = crash_log_path() {
            append_line(&path, CRASH_SOURCE, &info.to_string());
        }
        previous(info);
    }));
}

pub fn read_error_logs(max_lines: usize) -> String {
    let mut lines: Vec<String> = Vec::new();
    if let Some(text) = error_log_path().and_then(|path| fs::read_to_string(path).ok()) {
        lines.extend(text.lines().map(str::to_string));
    }
    if let Some(text) = crash_log_path().and_then(|path| fs::read_to_string(path).ok())
        && !text.trim().is_empty()
    {
        lines.push(CRASH_DIVIDER.into());
        lines.extend(text.lines().map(str::to_string));
    }
    let excess = lines.len().saturating_sub(max_lines);
    lines.drain(..excess);
    lines.join("\n")
}

pub(super) fn append_line(path: &Path, source: &str, message: &str) {
    if let Some(dir) = path.parent()
        && create_private_dir(dir).is_err()
    {
        return;
    }
    let now = unix_seconds();
    let line = format!(
        "[{} {} UTC] [{source}] {message}\n",
        civil_date(now),
        clock_time(now)
    );
    let written = OpenOptions::new()
        .create(true)
        .append(true)
        .mode(LOG_FILE_MODE)
        .open(path)
        .and_then(|mut file| file.write_all(line.as_bytes()))
        .is_ok();
    if written {
        trim_log(path);
    }
}

fn trim_log(path: &Path) {
    let too_big = fs::metadata(path).is_ok_and(|meta| meta.len() > LOG_MAX_BYTES);
    if !too_big {
        return;
    }
    let Ok(text) = fs::read_to_string(path) else {
        return;
    };
    let mut start = text.len().saturating_sub(LOG_KEEP_BYTES);
    while !text.is_char_boundary(start) {
        start += 1;
    }
    let tail = text[start..]
        .split_once('\n')
        .map_or(&text[start..], |(_, rest)| rest);
    write_private(path, tail).ok();
}
