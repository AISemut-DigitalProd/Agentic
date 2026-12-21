use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::index::resolve_app;

const GIO: &str = "gio";
const OPEN_APP_HINT: &str =
    "Use an app name such as Text Editor or a .desktop path under /usr/share/applications.";

pub fn open_app(raw: &str, dirs: &[PathBuf]) -> String {
    let raw = raw.trim();
    let entry = match resolve_app(raw, dirs) {
        Ok(entry) => entry,
        Err(reason) => return format!("{reason}. {OPEN_APP_HINT}"),
    };
    match gio(&["launch".as_ref(), entry.path.as_os_str()]) {
        Ok(()) => format!("Opened app {} ({})", entry.name, entry.path.display()),
        Err(error) => format!("Could not open app {}: {error}", entry.name),
    }
}

pub fn open_path(path: &Path) -> String {
    if !path.exists() {
        return format!("Path does not exist: {}", path.display());
    }
    match gio(&["open".as_ref(), path.as_os_str()]) {
        Ok(()) => format!("Opened {}", path.display()),
        Err(error) => format!("Linux could not open {}: {error}", path.display()),
    }
}

fn gio(args: &[&std::ffi::OsStr]) -> Result<(), String> {
    let output = Command::new(GIO)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| error.to_string())?;
    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
    }
}
