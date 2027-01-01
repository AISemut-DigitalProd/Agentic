use std::path::PathBuf;
use std::process::{Command, Stdio};

#[cfg(not(target_os = "macos"))]
use super::entry::DesktopEntry;
#[cfg(not(target_os = "macos"))]
use super::index::find_app;

#[cfg(not(target_os = "macos"))]
const GDBUS: &str = "gdbus";
#[cfg(not(target_os = "macos"))]
const BUS_NAME: &str = "org.freedesktop.DBus";
#[cfg(not(target_os = "macos"))]
const BUS_PATH: &str = "/org/freedesktop/DBus";
#[cfg(not(target_os = "macos"))]
const NAME_HAS_OWNER: &str = "org.freedesktop.DBus.NameHasOwner";
#[cfg(not(target_os = "macos"))]
const ACTIVATE: &str = "org.freedesktop.Application.Activate";
#[cfg(not(target_os = "macos"))]
const EMPTY_PLATFORM_DATA: &str = "{}";
#[cfg(not(target_os = "macos"))]
const OWNED_REPLY: &str = "(true,)";

#[cfg(target_os = "macos")]
pub fn focus_app(query: &str, _dirs: &[PathBuf]) -> String {
    let needle = query.trim();
    if needle.is_empty() {
        return no_match(needle);
    }
    let matched = find_running_mac_app(needle).unwrap_or_else(|| needle.to_string());
    let escaped = matched.replace('\\', "\\\\").replace('"', "\\\"");
    let script = format!("tell application \"{escaped}\" to activate");
    let output = Command::new("/usr/bin/osascript")
        .args(["-e", &script])
        .stdin(Stdio::null())
        .output();
    match output {
        Ok(res) if res.status.success() => format!("desktop_focus: brought {matched} to the front"),
        Ok(res) => format!(
            "desktop_focus: macOS could not activate {matched}: {}",
            String::from_utf8_lossy(&res.stderr).trim()
        ),
        Err(error) => format!("desktop_focus: osascript error: {error}"),
    }
}

#[cfg(target_os = "macos")]
fn find_running_mac_app(query: &str) -> Option<String> {
    let output = Command::new("/usr/bin/osascript")
        .args([
            "-e",
            "tell application \"System Events\" to get name of every process whose background only is false",
        ])
        .stdin(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let lower = query.to_ascii_lowercase();
    let list = String::from_utf8_lossy(&output.stdout);
    let names: Vec<String> = list
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    names
        .iter()
        .find(|n| n.to_ascii_lowercase() == lower)
        .or_else(|| names.iter().find(|n| n.to_ascii_lowercase().contains(&lower)))
        .cloned()
}

#[cfg(not(target_os = "macos"))]
pub fn focus_app(query: &str, dirs: &[PathBuf]) -> String {
    let query = query.trim();
    let Some(entry) = find_app(query, dirs) else {
        return no_match(query);
    };
    if !entry.dbus_activatable {
        return format!(
            "desktop_focus: {} cannot be activated over D-Bus. Click its window or start it with open_app.",
            entry.name
        );
    }
    if !is_running(&entry) {
        return no_match(query);
    }
    match activate(&entry) {
        Ok(()) => format!("desktop_focus: brought {} to the front", entry.name),
        Err(error) => format!("desktop_focus: GNOME refused to activate {}: {error}", entry.name),
    }
}

fn no_match(query: &str) -> String {
    format!("desktop_focus: no running app matches '{query}'")
}

#[cfg(not(target_os = "macos"))]
fn is_running(entry: &DesktopEntry) -> bool {
    gdbus(&["--dest", BUS_NAME, "--object-path", BUS_PATH, "--method", NAME_HAS_OWNER, &entry.id])
        .is_ok_and(|reply| reply.trim() == OWNED_REPLY)
}

#[cfg(not(target_os = "macos"))]
fn activate(entry: &DesktopEntry) -> Result<(), String> {
    gdbus(&["--dest", &entry.id, "--object-path", &entry.object_path(), "--method", ACTIVATE, EMPTY_PLATFORM_DATA])
        .map(|_| ())
}

#[cfg(not(target_os = "macos"))]
fn gdbus(args: &[&str]) -> Result<String, String> {
    let output = Command::new(GDBUS)
        .args(["call", "--session"])
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| error.to_string())?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
    }
}
