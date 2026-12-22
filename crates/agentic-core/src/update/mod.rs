mod http;
mod version;

use std::cmp::Ordering;

pub use http::{PrefetchedRelease, fetch_latest_release, parse_release_json};
pub use version::{Version, parse_version};

pub trait ReleaseSource {
    fn latest(&self) -> Result<ReleaseInfo, String>;
}

pub trait Updater {
    fn apply(&self, release: &ReleaseInfo) -> Result<(), String>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub version: String,
    pub notes: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateStatus {
    UpToDate,
    UpdateAvailable(ReleaseInfo),
}

pub fn check_for_update(source: &dyn ReleaseSource, current: &str) -> Result<UpdateStatus, String> {
    let current_version = parse_version(current)?;
    let release = source.latest()?;
    let latest = parse_version(&release.version)?;
    match latest.cmp(&current_version) {
        Ordering::Greater => Ok(UpdateStatus::UpdateAvailable(release)),
        _ => Ok(UpdateStatus::UpToDate),
    }
}

pub fn apply_update(updater: &dyn Updater, status: &UpdateStatus) -> Result<bool, String> {
    match status {
        UpdateStatus::UpToDate => Ok(false),
        UpdateStatus::UpdateAvailable(release) => updater.apply(release).map(|_| true),
    }
}
