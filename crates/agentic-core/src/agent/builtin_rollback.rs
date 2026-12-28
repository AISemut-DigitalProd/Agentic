use std::path::PathBuf;
use std::sync::Arc;

use serde_json::Value;

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::checkpoint::{CheckpointEntry, ShadowCheckpoints};
use crate::replay::UndoReport;

pub const ROLLBACK_UNAVAILABLE: &str = "File rollback is not configured.";
pub const NO_CHECKPOINTS: &str = "No file checkpoints for this session.";
pub const MISSING_STEP: &str = "Rollback needs a step number from op=list.";
const OP_LIST: &str = "list";
const OP_TO_STEP: &str = "to_step";
const UNKNOWN_OP: &str = "Unknown rollback op. Use list or to_step.";
const ROLLBACK_LOG: &str = "File rollback: ";
const ROLLBACK_FAILED: &str = "Rollback failed: ";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn with_shadow(mut self, shadow: Arc<ShadowCheckpoints>) -> Self {
        self.shadow = Some(shadow);
        self
    }

    pub(super) fn checkpoint_before_write(&mut self, paths: &[&str]) {
        self.snapshot_before_write(paths);
        let Some(shadow) = self.shadow.as_ref() else {
            return;
        };
        let paths: Vec<PathBuf> = paths
            .iter()
            .filter(|path| !path.trim().is_empty())
            .map(PathBuf::from)
            .collect();
        if paths.is_empty() {
            return;
        }
        let run_id = self.session_id();
        let step = self
            .next_replay_step()
            .unwrap_or_else(|| shadow.next_checkpoint_step(&run_id));
        let _ = shadow.checkpoint_before_step(&run_id, step, &paths);
    }

    pub(super) fn rollback_files(&mut self, action: &Value) -> ActionOutcome {
        let op = action["op"].as_str().unwrap_or(OP_LIST);
        let observation = match self.shadow.as_ref() {
            Some(shadow) => rollback_op(shadow, &self.session_id(), op, action),
            None => ROLLBACK_UNAVAILABLE.to_string(),
        };
        self.ui.log(&format!("{ROLLBACK_LOG}{op}"));
        ActionOutcome::Continue { observation }
    }
}

fn rollback_op(shadow: &ShadowCheckpoints, run_id: &str, op: &str, action: &Value) -> String {
    match op {
        OP_LIST => list_checkpoints(&shadow.checkpointed_steps(run_id)),
        OP_TO_STEP => rollback_to(shadow, run_id, action),
        _ => UNKNOWN_OP.to_string(),
    }
}

fn list_checkpoints(entries: &[CheckpointEntry]) -> String {
    if entries.is_empty() {
        return NO_CHECKPOINTS.to_string();
    }
    entries
        .iter()
        .map(|entry| {
            let files: Vec<String> = entry
                .files
                .iter()
                .map(|file| file.path.to_string_lossy().into_owned())
                .collect();
            format!("step {}: {}", entry.step, files.join(", "))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn rollback_to(shadow: &ShadowCheckpoints, run_id: &str, action: &Value) -> String {
    let Some(step) = action["step"].as_u64().and_then(|n| u32::try_from(n).ok()) else {
        return MISSING_STEP.to_string();
    };
    match shadow.rollback_to_step(run_id, step) {
        Ok(report) => describe_report(step, &report),
        Err(error) => format!("{ROLLBACK_FAILED}{error}"),
    }
}

fn describe_report(step: u32, report: &UndoReport) -> String {
    let mut lines = vec![format!(
        "Rolled back to before step {step}: {} restored, {} removed, {} failed.",
        report.restored.len(),
        report.removed.len(),
        report.failed.len()
    )];
    lines.extend(report.failed.iter().map(|path| format!("failed: {path}")));
    lines.join("\n")
}
