use std::path::PathBuf;
use std::process::{Command, Stdio};

use super::entry::DesktopEntry;
use super::index::find_app;

const GDBUS: &str = "gdbus";
const BUS_NAME: &str = "org.freedesktop.DBus";
const BUS_PATH: &str = "/org/freedesktop/DBus";
const NAME_HAS_OWNER: &str = "org.freedesktop.DBus.NameHasOwner";
const ACTIVATE: &str = "org.freedesktop.Application.Activate";
const EMPTY_PLATFORM_DATA: &str = "{}";
const OWNED_REPLY: &str = "(true,)";

pub fn focus_app(query: &str, dirs: &[PathBuf]) -> String {
    let query = query.trim();
    let Some(entry) = find_app(query, dirs) else {
        return no_match(query);
    };
    if !entry.dbus_activatable {
        return format!(
            "desktop_focus: GNOME on Wayland does not let AISemut_Agentic list or raise other apps' windows, and {} cannot be activated over D-Bus. Click its window with desktop_click or start it with open_app.",
            entry.name
        );
    }
    if !is_running(&entry) {
        return no_match(query);
    }
    match activate(&entry) {
        Ok(()) => format!(
            "desktop_focus: asked GNOME to bring {} to the front",
            entry.name
        ),
        Err(error) => format!(
            "desktop_focus: GNOME refused to activate {}: {error}",
            entry.name
        ),
    }
}

fn no_match(query: &str) -> String {
    format!("desktop_focus: no running app matches '{query}'")
}

fn is_running(entry: &DesktopEntry) -> bool {
    gdbus(&[
        "--dest",
        BUS_NAME,
        "--object-path",
        BUS_PATH,
        "--method",
        NAME_HAS_OWNER,
        &entry.id,
    ])
    .is_ok_and(|reply| reply.trim() == OWNED_REPLY)
}

fn activate(entry: &DesktopEntry) -> Result<(), String> {
    gdbus(&[
        "--dest",
        &entry.id,
        "--object-path",
        &entry.object_path(),
        "--method",
        ACTIVATE,
        EMPTY_PLATFORM_DATA,
    ])
    .map(|_| ())
}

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
