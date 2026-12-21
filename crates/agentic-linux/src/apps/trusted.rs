use std::fs;
use std::path::{Path, PathBuf};

use super::entry::DesktopEntry;

const DESKTOP_EXTENSION: &str = "desktop";

pub fn read_trusted_entry(path: &Path, dirs: &[PathBuf]) -> Result<DesktopEntry, String> {
    let shown = path.display();
    if path.extension().is_none_or(|ext| ext != DESKTOP_EXTENSION) {
        return Err(format!("Not a .desktop file: {shown}"));
    }
    let resolved =
        fs::canonicalize(path).map_err(|error| format!("Cannot resolve {shown}: {error}"))?;
    if !inside_any(&resolved, dirs) {
        return Err(format!(
            "Refused {shown}: a .desktop path must resolve inside an application directory ({})",
            listed(dirs)
        ));
    }
    DesktopEntry::read(&resolved).ok_or_else(|| format!("Not a launchable app entry: {shown}"))
}

fn inside_any(resolved: &Path, dirs: &[PathBuf]) -> bool {
    dirs.iter()
        .filter_map(|dir| fs::canonicalize(dir).ok())
        .any(|dir| resolved.starts_with(dir))
}

fn listed(dirs: &[PathBuf]) -> String {
    dirs.iter()
        .map(|dir| dir.display().to_string())
        .collect::<Vec<_>>()
        .join(", ")
}
