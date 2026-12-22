use std::process::{Command, Stdio};

pub const PYTHON: &str = "python3";
pub const ATSPI_UNAVAILABLE: &str =
    "AT-SPI is unavailable (needs python3 with PyGObject and the gir1.2-atspi-2.0 package)";

const DUMP_SCRIPT: &str = r#"
import gi
gi.require_version("Atspi", "2.0")
from gi.repository import Atspi

def clean(text):
    return " ".join((text or "").split())

def row(node):
    box = Atspi.Component.get_extents(node, Atspi.CoordType.SCREEN)
    showing = node.get_state_set().contains(Atspi.StateType.SHOWING)
    print("\t".join([node.get_role_name(), clean(node.get_name()), str(box.x), str(box.y), str(box.width), str(box.height), "1" if showing else "0"]))

def walk(node):
    for index in range(node.get_child_count()):
        child = node.get_child_at_index(index)
        if child is None:
            continue
        try:
            row(child)
        except Exception:
            pass
        walk(child)

desktop = Atspi.get_desktop(0)
for app_index in range(desktop.get_child_count()):
    app = desktop.get_child_at_index(app_index)
    for window_index in range(app.get_child_count()):
        window = app.get_child_at_index(window_index)
        if window.get_state_set().contains(Atspi.StateType.ACTIVE):
            walk(window)
"#;

pub trait AccessibilityPort {
    fn dump_focused_window(&self) -> Result<String, String>;
}

pub struct AtspiShell;

impl AccessibilityPort for AtspiShell {
    fn dump_focused_window(&self) -> Result<String, String> {
        let output = Command::new(PYTHON)
            .args(["-c", DUMP_SCRIPT])
            .stdin(Stdio::null())
            .output()
            .map_err(|_| ATSPI_UNAVAILABLE.to_string())?;
        if !output.status.success() {
            return Err(ATSPI_UNAVAILABLE.to_string());
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }
}
