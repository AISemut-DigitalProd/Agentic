use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::Serialize;

use super::record::{TrajectoryOptions, export_run_record};
use crate::checkpoint::RunStore;
use crate::checkpoint::store::is_run_file;
use crate::replay::ReplayStore;
use crate::settings::write_private;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct TrajectoryReport {
    pub exported: usize,
    pub skipped: usize,
    pub output: PathBuf,
}

fn run_files(store: &RunStore) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(store.dir()) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| is_run_file(path))
        .collect();
    files.sort();
    files
}

pub fn export_trajectories(
    store: &RunStore,
    replay: Option<&ReplayStore>,
    output: &Path,
    options: TrajectoryOptions,
) -> io::Result<TrajectoryReport> {
    let output_dir = output.parent().ok_or(io::ErrorKind::InvalidInput)?;
    fs::create_dir_all(output_dir)?;
    let mut report = TrajectoryReport {
        output: output.to_path_buf(),
        ..TrajectoryReport::default()
    };
    let mut lines = String::new();
    for file in run_files(store) {
        match export_run_record(&file, replay, output_dir, options) {
            Ok(record) => {
                lines.push_str(&record.to_string());
                lines.push('\n');
                report.exported += 1;
            }
            Err(_) => report.skipped += 1,
        }
    }
    write_private(output, &lines)?;
    Ok(report)
}
