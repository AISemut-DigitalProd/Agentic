use std::fs;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::placement::Home;
use crate::settings::write_private;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PetPrefs {
    pub home: Home,
    pub roam: bool,
    pub mini: bool,
    pub sound: bool,
    pub reminders: bool,
    pub hidden: bool,
}

impl Default for PetPrefs {
    fn default() -> Self {
        Self {
            home: Home::default(),
            roam: true,
            mini: false,
            sound: true,
            reminders: true,
            hidden: false,
        }
    }
}

impl PetPrefs {
    pub fn parse(raw: &str) -> Self {
        let mut prefs = serde_json::from_str::<Self>(raw).unwrap_or_default();
        prefs.home = prefs.home.sanitized();
        prefs
    }

    pub fn load(path: &Path) -> Self {
        fs::read_to_string(path)
            .map(|text| Self::parse(&text))
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        let json = serde_json::to_string_pretty(self).map_err(io::Error::other)?;
        write_private(path, &json)
    }

    pub fn set_flag(&mut self, key: &str, value: bool) -> bool {
        let slot = match key {
            "roam" => &mut self.roam,
            "mini" => &mut self.mini,
            "sound" => &mut self.sound,
            "reminders" => &mut self.reminders,
            "hidden" => &mut self.hidden,
            _ => return false,
        };
        *slot = value;
        true
    }
}
