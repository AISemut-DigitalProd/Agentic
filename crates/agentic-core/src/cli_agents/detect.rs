use std::env;
use std::path::{Path, PathBuf};

use super::meta::meta;

pub const SYSTEM_BIN_DIRS: [&str; 3] = [
    "/opt/homebrew/bin",
    "/usr/local/bin",
    "/Applications/ServBay/package/node/current/bin",
];
pub const HOME_BIN_DIRS: [&str; 6] = [
    ".local/bin",
    ".opencode/bin",
    ".npm-global/bin",
    ".cargo/bin",
    ".nvm/current/bin",
    ".bun/bin",
];
const EXECUTABLE_BITS: u32 = 0o111;
const HOME_PREFIX: &str = "~/";

pub fn home_dir() -> Option<PathBuf> {
    env::var_os("HOME")
        .or_else(|| env::var_os("USERPROFILE"))
        .map(PathBuf::from)
}

pub fn extra_search_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = SYSTEM_BIN_DIRS.iter().map(PathBuf::from).collect();
    if let Some(home) = home_dir() {
        dirs.extend(HOME_BIN_DIRS.iter().map(|dir| home.join(dir)));
    }
    dirs
}

pub fn detect_binary(id: &str, custom_command: &str) -> Option<PathBuf> {
    let custom = custom_command.trim();
    if !custom.is_empty() {
        return detect_custom(custom);
    }
    let name = meta(id)?.default_bin?;
    search_path(name).or_else(|| search_dirs(name, &extra_search_dirs()))
}

fn detect_custom(custom: &str) -> Option<PathBuf> {
    let expanded = expand_tilde(custom);
    if is_executable(&expanded) {
        return Some(expanded);
    }
    search_path(custom)
}

pub fn expand_tilde(raw: &str) -> PathBuf {
    match (raw.strip_prefix(HOME_PREFIX), home_dir()) {
        (Some(rest), Some(home)) => home.join(rest),
        _ => PathBuf::from(raw),
    }
}

pub fn search_path(name: &str) -> Option<PathBuf> {
    let path = env::var_os("PATH")?;
    let dirs: Vec<PathBuf> = env::split_paths(&path).collect();
    search_dirs(name, &dirs)
}

pub fn search_dirs(name: &str, dirs: &[PathBuf]) -> Option<PathBuf> {
    dirs.iter()
        .flat_map(|dir| candidate_names(name).map(move |file| dir.join(file)))
        .find(|candidate| is_executable(candidate))
}

#[cfg(windows)]
fn candidate_names(name: &str) -> impl Iterator<Item = String> {
    ["exe", "cmd", "bat"]
        .into_iter()
        .map(move |extension| format!("{name}.{extension}"))
        .chain(std::iter::once(name.to_string()))
}

#[cfg(not(windows))]
fn candidate_names(name: &str) -> impl Iterator<Item = String> {
    std::iter::once(name.to_string())
}

#[cfg(unix)]
pub fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.metadata()
        .is_ok_and(|info| info.is_file() && info.permissions().mode() & EXECUTABLE_BITS != 0)
}

#[cfg(not(unix))]
pub fn is_executable(path: &Path) -> bool {
    path.is_file()
}
