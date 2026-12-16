use std::env;
use std::fs;
use std::path::PathBuf;

const NVM_NODE_DIR: &str = ".nvm/versions/node";
const HOME_BIN_DIRS: [&str; 4] = [".volta/bin", ".bun/bin", ".cargo/bin", ".local/bin"];
const SYSTEM_BIN_DIRS: [&str; 5] = ["/usr/local/bin", "/usr/bin", "/bin", "/usr/sbin", "/sbin"];

pub fn enriched_path() -> String {
    let mut dirs: Vec<String> = Vec::new();
    if let Some(home) = env::var_os("HOME").map(PathBuf::from) {
        dirs.extend(latest_nvm_bin(&home));
        dirs.extend(
            HOME_BIN_DIRS
                .iter()
                .map(|rel| home.join(rel))
                .filter(|path| path.is_dir())
                .map(|path| path.to_string_lossy().into_owned()),
        );
    }
    dirs.extend(SYSTEM_BIN_DIRS.iter().map(|dir| dir.to_string()));
    let current = env::var("PATH").unwrap_or_default();
    for part in current.split(':').filter(|part| !part.is_empty()) {
        if !dirs.iter().any(|dir| dir == part) {
            dirs.push(part.to_string());
        }
    }
    dirs.join(":")
}

fn latest_nvm_bin(home: &std::path::Path) -> Option<String> {
    let entries = fs::read_dir(home.join(NVM_NODE_DIR)).ok()?;
    let mut bins: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path().join("bin"))
        .filter(|path| path.is_dir())
        .collect();
    bins.sort();
    bins.pop().map(|path| path.to_string_lossy().into_owned())
}
