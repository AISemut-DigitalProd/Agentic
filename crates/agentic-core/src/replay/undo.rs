use std::fs;
use std::path::Path;

use serde::Serialize;

use super::irreversible::irreversible_steps;
use super::store::ReplayStore;
use super::types::IrreversibleAction;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct UndoReport {
    pub restored: Vec<String>,
    pub removed: Vec<String>,
    pub failed: Vec<String>,
    pub cannot_undo: Vec<IrreversibleAction>,
}

pub fn undo_files_from(store: &ReplayStore, run_id: &str, from_step: u32) -> UndoReport {
    let steps = store.steps(run_id);
    let mut report = UndoReport {
        cannot_undo: irreversible_steps(&steps, from_step),
        ..UndoReport::default()
    };
    let snapshots = steps
        .iter()
        .rev()
        .filter(|step| step.index >= from_step)
        .flat_map(|step| step.files.iter().rev());
    for snapshot in snapshots {
        let path = Path::new(&snapshot.path);
        let outcome = match &snapshot.before {
            Some(content) => fs::write(path, content).map(|()| &mut report.restored),
            None if path.exists() => fs::remove_file(path).map(|()| &mut report.removed),
            None => continue,
        };
        match outcome {
            Ok(bucket) => bucket.push(snapshot.path.clone()),
            Err(_) => report.failed.push(snapshot.path.clone()),
        }
    }
    report
}
