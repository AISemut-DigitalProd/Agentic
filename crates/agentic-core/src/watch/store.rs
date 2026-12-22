use std::fs;
use std::path::PathBuf;

use super::limits::{
    INTERVAL_TOO_SHORT, MAX_ACTIVE_WATCHES, MIN_WATCH_INTERVAL_SECS, TOO_MANY_WATCHES,
};
use super::spec::WatchSpec;
use crate::settings::write_private;

const SAVE_FAILED: &str = "Could not save watches";

#[derive(Clone)]
pub struct WatchStore {
    path: PathBuf,
}

impl WatchStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn list(&self) -> Vec<WatchSpec> {
        fs::read_to_string(&self.path)
            .ok()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default()
    }

    pub fn get(&self, id: &str) -> Option<WatchSpec> {
        self.list().into_iter().find(|spec| spec.id == id)
    }

    pub fn validate_new(&self, interval_secs: u64) -> Result<(), String> {
        if interval_secs < MIN_WATCH_INTERVAL_SECS {
            return Err(INTERVAL_TOO_SHORT.into());
        }
        if self.list().len() >= MAX_ACTIVE_WATCHES {
            return Err(TOO_MANY_WATCHES.into());
        }
        Ok(())
    }

    pub fn insert(&self, spec: WatchSpec) -> Result<(), String> {
        let mut specs = self.list();
        specs.push(spec);
        self.save(&specs)
    }

    pub fn remove(&self, id: &str) -> bool {
        let mut specs = self.list();
        let before = specs.len();
        specs.retain(|spec| spec.id != id);
        specs.len() != before && self.save(&specs).is_ok()
    }

    pub fn update_last_value(&self, id: &str, value: &str) -> Result<(), String> {
        let mut specs = self.list();
        for spec in specs.iter_mut().filter(|spec| spec.id == id) {
            spec.last_value = Some(value.to_string());
        }
        self.save(&specs)
    }

    fn save(&self, specs: &[WatchSpec]) -> Result<(), String> {
        let raw = serde_json::to_string_pretty(specs).map_err(|error| error.to_string())?;
        write_private(&self.path, &raw).map_err(|error| format!("{SAVE_FAILED}: {error}"))
    }
}
