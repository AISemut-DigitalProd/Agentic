use std::env;
use std::path::{Path, PathBuf};

use crate::settings::home_dir;

pub const VECTOR_CLIS: [&str; 3] = ["svgo", "potrace", "inkscape"];
const PATH_ENV: &str = "PATH";
const EXTRA_DIRS: [&str; 2] = ["/usr/local/bin", "/snap/bin"];
const HOME_BIN_DIRS: [&str; 2] = [".local/bin", ".npm-global/bin"];
const NOT_FOUND: &str = "not found";

pub fn cli_search_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = env::var_os(PATH_ENV)
        .map(|value| env::split_paths(&value).collect())
        .unwrap_or_default();
    dirs.extend(EXTRA_DIRS.iter().map(PathBuf::from));
    let home = home_dir();
    dirs.extend(HOME_BIN_DIRS.iter().map(|dir| home.join(dir)));
    dirs
}

pub fn detect_vector_clis_in(dirs: &[PathBuf]) -> Vec<(&'static str, PathBuf)> {
    VECTOR_CLIS
        .iter()
        .filter_map(|name| {
            dirs.iter()
                .map(|dir| dir.join(name))
                .find(|candidate| candidate.is_file())
                .map(|path| (*name, path))
        })
        .collect()
}

pub fn detect_vector_clis() -> Vec<(&'static str, PathBuf)> {
    detect_vector_clis_in(&cli_search_dirs())
}

pub fn doctor_report(detected: &[(&'static str, PathBuf)]) -> String {
    let status = |name: &str| {
        detected
            .iter()
            .find(|(cli, _)| *cli == name)
            .map(|(_, path)| display(path))
            .unwrap_or_else(|| NOT_FOUND.to_string())
    };
    format!(
        "[vector-tools] builtin=ready (zero-dependency SVG optimizer); svgo={}; potrace={}; inkscape={}; tips: npm i -g svgo, sudo apt install potrace, sudo apt install inkscape.",
        status("svgo"),
        status("potrace"),
        status("inkscape")
    )
}

fn display(path: &Path) -> String {
    path.display().to_string()
}
