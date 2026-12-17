use std::fs;
use std::path::{Path, PathBuf};

const ENTRY_GROUP: &str = "[Desktop Entry]";
const DESKTOP_SUFFIX: &str = ".desktop";
const TRUE_VALUE: &str = "true";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesktopEntry {
    pub path: PathBuf,
    pub id: String,
    pub name: String,
    pub exec: String,
    pub dbus_activatable: bool,
}

impl DesktopEntry {
    pub fn read(path: &Path) -> Option<Self> {
        let text = fs::read_to_string(path).ok()?;
        let id = path
            .file_name()?
            .to_str()?
            .strip_suffix(DESKTOP_SUFFIX)?
            .to_string();
        let mut entry = Self {
            path: path.to_path_buf(),
            id,
            name: String::new(),
            exec: String::new(),
            dbus_activatable: false,
        };
        let mut in_entry = false;
        for line in text.lines().map(str::trim) {
            if line.starts_with('[') {
                in_entry = line == ENTRY_GROUP;
                continue;
            }
            let Some((key, value)) = line.split_once('=').filter(|_| in_entry) else {
                continue;
            };
            match key.trim() {
                "Name" => entry.name = value.trim().to_string(),
                "Exec" => entry.exec = value.trim().to_string(),
                "DBusActivatable" => entry.dbus_activatable = value.trim() == TRUE_VALUE,
                "Type" if value.trim() != "Application" => return None,
                _ => {}
            }
        }
        (!entry.name.is_empty()).then_some(entry)
    }

    pub fn program(&self) -> String {
        let command = self.exec.split_whitespace().next().unwrap_or_default();
        Path::new(command)
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default()
            .to_string()
    }

    pub fn object_path(&self) -> String {
        format!("/{}", self.id.replace('.', "/").replace('-', "_"))
    }
}
