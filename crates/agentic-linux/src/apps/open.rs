use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[cfg(not(target_os = "macos"))]
use super::index::resolve_app;

#[cfg(not(target_os = "macos"))]
const GIO: &str = "gio";
#[cfg(not(target_os = "macos"))]
const OPEN_APP_HINT: &str =
    "Use an app name such as Text Editor or a .desktop path under /usr/share/applications.";

#[cfg(target_os = "macos")]
pub fn open_app(raw: &str, _dirs: &[PathBuf]) -> String {
    let raw = raw.trim();
    if raw.is_empty() {
        return "App name is required.".to_string();
    }
    let args: Vec<&std::ffi::OsStr> = if raw.ends_with(".app") && Path::new(raw).exists() {
        vec![raw.as_ref()]
    } else {
        vec!["-a".as_ref(), raw.as_ref()]
    };
    match mac_open(&args) {
        Ok(()) => format!("Opened macOS app {raw}"),
        Err(error) => format!("Could not open macOS app {raw}: {error}"),
    }
}

#[cfg(not(target_os = "macos"))]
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
    #[cfg(target_os = "macos")]
    {
        match mac_open(&[path.as_os_str()]) {
            Ok(()) => format!("Opened {}", path.display()),
            Err(error) => format!("macOS could not open {}: {error}", path.display()),
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        match gio(&["open".as_ref(), path.as_os_str()]) {
            Ok(()) => format!("Opened {}", path.display()),
            Err(error) => format!("Linux could not open {}: {error}", path.display()),
        }
    }
}

#[cfg(target_os = "macos")]
fn mac_open(args: &[&std::ffi::OsStr]) -> Result<(), String> {
    let output = Command::new("/usr/bin/open")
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

#[cfg(not(target_os = "macos"))]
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
