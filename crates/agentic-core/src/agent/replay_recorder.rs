use std::fs;
use std::path::Path;
use std::sync::Arc;

use serde_json::Value;

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::checkpoint::unix_seconds;
use crate::memory::{REPLAY_MAX_BYTES, RETENTION_DISABLED, purge_replay};
use crate::replay::{FileSnapshot, ReplayStore, StepInput, Thumbnailer};

pub const MAX_SNAPSHOT_BYTES: u64 = 1_048_576;
const ASYNC_PLACEHOLDER: &str = "(running in the background)";
const HANDLED_PLACEHOLDER: &str = "(handled)";

pub trait StepCapture: Send + Sync {
    fn screenshot_png(&self) -> Option<Vec<u8>>;
}

#[derive(Clone)]
pub struct ReplayRecorder {
    store: ReplayStore,
    thumbnailer: Arc<dyn Thumbnailer + Send + Sync>,
    capture: Arc<dyn StepCapture>,
}

impl ReplayRecorder {
    pub fn new(
        store: ReplayStore,
        thumbnailer: Arc<dyn Thumbnailer + Send + Sync>,
        capture: Arc<dyn StepCapture>,
    ) -> Self {
        Self {
            store,
            thumbnailer,
            capture,
        }
    }

    pub fn store(&self) -> &ReplayStore {
        &self.store
    }

    pub fn next_step(&self, run_id: &str) -> u32 {
        self.store
            .steps(run_id)
            .last()
            .map_or(1, |step| step.index + 1)
    }

    fn record(&self, run_id: &str, input: StepInput) {
        let _ = self.store.record(run_id, input, self.thumbnailer.as_ref());
    }

    fn purge(&self) {
        let _ = purge_replay(
            &self.store,
            RETENTION_DISABLED,
            REPLAY_MAX_BYTES,
            unix_seconds(),
        );
    }
}

fn outcome_observation(outcome: &ActionOutcome) -> String {
    match outcome {
        ActionOutcome::Continue { observation }
        | ActionOutcome::Wait { observation, .. }
        | ActionOutcome::Pause { observation, .. } => observation.clone(),
        ActionOutcome::Done { summary } => summary.clone(),
        ActionOutcome::Stop { reason } => reason.clone(),
        ActionOutcome::AskUser { question } => question.text.clone(),
        ActionOutcome::Async => ASYNC_PLACEHOLDER.to_string(),
        ActionOutcome::Handled => HANDLED_PLACEHOLDER.to_string(),
    }
}

fn snapshot_file(path: &Path) -> Option<FileSnapshot> {
    let before = match fs::metadata(path) {
        Ok(meta) if meta.len() > MAX_SNAPSHOT_BYTES => return None,
        Ok(_) => Some(fs::read_to_string(path).ok()?),
        Err(_) => None,
    };
    Some(FileSnapshot {
        path: path.to_string_lossy().into_owned(),
        before,
    })
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn begin_replay(&mut self) {
        self.replay_files.clear();
        if let Some(replay) = &self.replay {
            replay.purge();
        }
    }

    pub(super) fn snapshot_before_write(&mut self, paths: &[&str]) {
        if self.replay.is_none() {
            return;
        }
        let Some(files) = self.files.as_ref() else {
            return;
        };
        let snapshots: Vec<FileSnapshot> = paths
            .iter()
            .filter(|raw| !raw.trim().is_empty())
            .filter_map(|raw| files.resolve_workspace(raw).ok())
            .filter_map(|path| snapshot_file(&path))
            .collect();
        self.replay_files.extend(snapshots);
    }

    pub(super) fn record_replay_step(&mut self, action: &Value, outcome: &ActionOutcome) {
        let files = std::mem::take(&mut self.replay_files);
        let Some(replay) = &self.replay else {
            return;
        };
        let url = self
            .executor
            .page_view()
            .map(|view| view.url)
            .unwrap_or_default();
        let screenshot_png = if url.is_empty() {
            None
        } else {
            replay.capture.screenshot_png()
        };
        let input = StepInput {
            at: unix_seconds(),
            action: action.clone(),
            observation: outcome_observation(outcome),
            url,
            screenshot_png,
            files,
        };
        replay.record(&self.session_id(), input);
    }

    pub(super) fn next_replay_step(&self) -> Option<u32> {
        self.replay
            .as_ref()
            .map(|replay| replay.next_step(&self.session_id()))
    }
}
