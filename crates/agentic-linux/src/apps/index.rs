use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use super::entry::DesktopEntry;
use super::trusted::read_trusted_entry;

const DATA_HOME_ENV: &str = "XDG_DATA_HOME";
const DATA_DIRS_ENV: &str = "XDG_DATA_DIRS";
const HOME_ENV: &str = "HOME";
const DEFAULT_DATA_DIRS: &str = "/usr/local/share:/usr/share";
const LOCAL_SHARE: &str = ".local/share";
const APPLICATIONS: &str = "applications";
const IGNORED_SUFFIXES: [&str; 2] = [".app", ".desktop"];
const DESKTOP_EXTENSION: &str = "desktop";

pub fn application_dirs() -> Vec<PathBuf> {
    let data_home = env::var_os(DATA_HOME_ENV)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| env::var_os(HOME_ENV).map(|home| PathBuf::from(home).join(LOCAL_SHARE)));
    let data_dirs = env::var(DATA_DIRS_ENV)
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| DEFAULT_DATA_DIRS.to_string());
    data_home
        .into_iter()
        .chain(env::split_paths(&data_dirs))
        .map(|dir| dir.join(APPLICATIONS))
        .filter(|dir| dir.is_dir())
        .collect()
}

pub fn find_app(query: &str, dirs: &[PathBuf]) -> Option<DesktopEntry> {
    resolve_app(query, dirs).ok()
}

pub fn resolve_app(query: &str, dirs: &[PathBuf]) -> Result<DesktopEntry, String> {
    let direct = Path::new(query.trim());
    if direct.is_absolute() {
        return read_trusted_entry(direct, dirs);
    }
    search_app(query, dirs).ok_or_else(|| format!("App not found: '{}'", query.trim()))
}

fn search_app(query: &str, dirs: &[PathBuf]) -> Option<DesktopEntry> {
    let needle = normalized(query);
    if needle.is_empty() {
        return None;
    }
    let entries: Vec<DesktopEntry> = dirs.iter().flat_map(|dir| entries_in(dir)).collect();
    let exact = |entry: &&DesktopEntry| {
        [&entry.id, &entry.name, &entry.program()]
            .iter()
            .any(|label| label.to_lowercase() == needle)
    };
    let suffix = |entry: &&DesktopEntry| entry.id.to_lowercase().ends_with(&format!(".{needle}"));
    let partial = |entry: &&DesktopEntry| entry.name.to_lowercase().contains(&needle);
    entries
        .iter()
        .find(exact)
        .or_else(|| entries.iter().find(suffix))
        .or_else(|| entries.iter().find(partial))
        .cloned()
}

fn normalized(query: &str) -> String {
    let mut needle = query.trim().to_lowercase();
    for suffix in IGNORED_SUFFIXES {
        if let Some(stripped) = needle.strip_suffix(suffix) {
            needle = stripped.to_string();
        }
    }
    needle
}

fn entries_in(dir: &Path) -> Vec<DesktopEntry> {
    let Ok(listing) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = listing
        .filter_map(|item| item.ok().map(|item| item.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == DESKTOP_EXTENSION))
        .collect();
    paths.sort();
    paths
        .iter()
        .filter_map(|path| DesktopEntry::read(path))
        .collect()
}
