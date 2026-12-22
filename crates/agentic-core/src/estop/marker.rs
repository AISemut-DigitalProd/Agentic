use std::fs::{self, File};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::settings::write_private;

pub const ESTOP_FILE_NAME: &str = "ESTOP";
pub const UNSPECIFIED_REASON: &str = "no reason given";
pub const NO_MARKER_PATHS_ERROR: &str = "No emergency stop marker location is configured.";
pub const PAUSED_REPLY: &str =
    "Emergency stop is engaged. New work is paused until the stop is released.";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StopState {
    pub engaged_at: Option<u64>,
    pub reason: Option<String>,
}

#[derive(Serialize)]
struct MarkerBody<'a> {
    engaged_at: u64,
    reason: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmergencyStop {
    markers: Vec<PathBuf>,
}

impl EmergencyStop {
    pub fn new(markers: Vec<PathBuf>) -> Self {
        let mut unique: Vec<PathBuf> = Vec::new();
        for marker in markers {
            if !unique.contains(&marker) {
                unique.push(marker);
            }
        }
        Self { markers: unique }
    }

    pub fn in_dir(dir: &Path) -> Self {
        Self::new(vec![dir.join(ESTOP_FILE_NAME)])
    }

    pub fn is_engaged(&self) -> bool {
        self.markers.iter().any(|marker| marker_present(marker))
    }

    pub fn engage(&self, reason: &str, engaged_at: u64) -> Result<(), String> {
        let Some(primary) = self.markers.first() else {
            return Err(NO_MARKER_PATHS_ERROR.into());
        };
        if self.is_engaged() {
            return Ok(());
        }
        let reason = match reason.trim() {
            "" => UNSPECIFIED_REASON,
            trimmed => trimmed,
        };
        let body = serde_json::to_string(&MarkerBody { engaged_at, reason })
            .map_err(|error| error.to_string())?;
        let written = write_marker(primary, &body);
        if written.is_ok() || marker_present(primary) {
            return Ok(());
        }
        written
    }

    pub fn disengage(&self) -> Result<(), String> {
        let mut failure = None;
        for marker in &self.markers {
            match fs::remove_file(marker) {
                Err(error) if error.kind() != ErrorKind::NotFound => {
                    failure = Some(error.to_string());
                }
                _ => {}
            }
        }
        failure.map_or(Ok(()), Err)
    }

    pub fn state(&self) -> Option<StopState> {
        if !self.is_engaged() {
            return None;
        }
        let parsed = self
            .markers
            .iter()
            .filter_map(|marker| fs::read_to_string(marker).ok())
            .find_map(|raw| serde_json::from_str::<StopState>(&raw).ok());
        Some(parsed.unwrap_or(StopState {
            engaged_at: None,
            reason: None,
        }))
    }

    pub fn paused_reply(&self) -> &'static str {
        PAUSED_REPLY
    }
}

fn marker_present(marker: &Path) -> bool {
    match fs::metadata(marker) {
        Ok(_) => true,
        Err(error) => error.kind() != ErrorKind::NotFound,
    }
}

fn write_marker(marker: &Path, body: &str) -> Result<(), String> {
    if let Some(parent) = marker.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    if write_private(marker, body).is_ok() {
        return Ok(());
    }
    File::create(marker)
        .map(|_| ())
        .map_err(|error| error.to_string())
}
