use std::fs;
use std::path::{Path, PathBuf};

const USER_DIRS_FILE: &str = ".config/user-dirs.dirs";
const PICTURES_KEY: &str = "XDG_PICTURES_DIR=";
const HOME_TOKEN: &str = "$HOME";
const PICTURES_FALLBACK: &str = "Pictures";

pub fn pictures_dir(home: &Path) -> PathBuf {
    fs::read_to_string(home.join(USER_DIRS_FILE))
        .ok()
        .and_then(|text| pictures_from_user_dirs(&text, home))
        .unwrap_or_else(|| home.join(PICTURES_FALLBACK))
}

fn pictures_from_user_dirs(text: &str, home: &Path) -> Option<PathBuf> {
    let value = text
        .lines()
        .map(str::trim)
        .find_map(|line| line.strip_prefix(PICTURES_KEY))?
        .trim()
        .trim_matches('"');
    let path = match value.strip_prefix(HOME_TOKEN) {
        Some(rest) => home.join(rest.trim_start_matches('/')),
        None => PathBuf::from(value),
    };
    (path.is_absolute() && path != home).then_some(path)
}
