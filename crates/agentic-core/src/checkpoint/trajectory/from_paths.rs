use std::io;
use std::path::Path;

use super::batch::{TrajectoryReport, export_session, export_trajectories};
use super::options::TrajectoryOptions;
use crate::approval::AccountSites;
use crate::checkpoint::RunStore;
use crate::replay::ReplayStore;
use crate::settings::AppPaths;

#[derive(Debug, Clone, Default)]
pub struct ExportSelection<'a> {
    pub session: Option<&'a str>,
    pub include_screenshots: bool,
    pub include_message_images: bool,
    pub overwrite: bool,
}

pub fn export_for_paths(
    paths: &AppPaths,
    selection: &ExportSelection,
    output: &Path,
) -> io::Result<TrajectoryReport> {
    let runs = RunStore::at(paths.runs_dir());
    let replay = ReplayStore::at(paths.replay_dir());
    let options = TrajectoryOptions {
        include_screenshots: selection.include_screenshots,
        include_message_images: selection.include_message_images,
        overwrite: selection.overwrite,
        account_sites: AccountSites::at(paths.accounts_file()),
    };
    match selection.session {
        Some(id) => export_session(&runs, id, Some(&replay), output, options),
        None => export_trajectories(&runs, Some(&replay), output, options),
    }
}
