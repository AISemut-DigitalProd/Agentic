use std::io;
use std::path::PathBuf;

use serde::Serialize;

use super::service::ShadowCheckpoints;
use crate::replay::{ReplayStore, StepSummary, UndoReport, irreversible_steps, undo_files_from};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StepCheckpointView {
    pub summary: StepSummary,
    pub commit: Option<String>,
}

pub struct RollbackService<'a> {
    pub replay: &'a ReplayStore,
    pub shadow: &'a ShadowCheckpoints,
}

impl RollbackService<'_> {
    pub fn next_step(&self, run_id: &str) -> u32 {
        self.replay
            .steps(run_id)
            .last()
            .map_or(1, |step| step.index + 1)
    }

    pub fn checkpoint_next_step(&self, run_id: &str, paths: &[PathBuf]) -> io::Result<u32> {
        let step = self.next_step(run_id);
        self.shadow.checkpoint_before_step(run_id, step, paths)?;
        Ok(step)
    }

    pub fn steps(&self, run_id: &str) -> Vec<StepCheckpointView> {
        self.replay
            .timeline(run_id)
            .into_iter()
            .map(|summary| StepCheckpointView {
                commit: self.shadow.commit_for_step(run_id, summary.index),
                summary,
            })
            .collect()
    }

    pub fn rollback(&self, run_id: &str, from_step: u32) -> UndoReport {
        if !self.shadow.has_checkpoints(run_id) {
            return undo_files_from(self.replay, run_id, from_step);
        }
        let Ok(mut report) = self.shadow.rollback_to_step(run_id, from_step) else {
            return undo_files_from(self.replay, run_id, from_step);
        };
        report.cannot_undo = irreversible_steps(&self.replay.steps(run_id), from_step);
        report
    }
}
