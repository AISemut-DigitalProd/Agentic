use std::path::{Path, PathBuf};

use super::lineage::{is_conversation, message_role, message_text, status_label};
use super::types::{SessionMessage, SessionView};
use crate::checkpoint::run_checkpoint::RunCheckpoint;
use crate::checkpoint::store::{RunStore, is_run_file};

pub const DEFAULT_SCROLL_WINDOW: usize = 5;
const MIN_SCROLL_WINDOW: usize = 1;
const MAX_SCROLL_WINDOW: usize = 20;
const READ_HEAD: usize = 20;
const READ_TAIL: usize = 10;
const MESSAGE_CHARS: usize = 2000;
const RUN_ID_PREFIX: &str = "run-";
const RUN_ID_SEPARATOR: char = '-';

pub(super) fn read_view(runs_dir: &Path, id: &str) -> Option<SessionView> {
    let run = load_run(runs_dir, id)?;
    let conversation = conversation(&run);
    let total = conversation.len();
    let messages = if total <= READ_HEAD + READ_TAIL {
        conversation
    } else {
        let mut kept = conversation[..READ_HEAD].to_vec();
        kept.extend_from_slice(&conversation[total - READ_TAIL..]);
        kept
    };
    Some(view(id, &run, total, messages))
}

pub(super) fn scroll_view(
    runs_dir: &Path,
    id: &str,
    around: usize,
    window: usize,
) -> Option<SessionView> {
    let run = load_run(runs_dir, id)?;
    let conversation = conversation(&run);
    let total = conversation.len();
    let window = window.clamp(MIN_SCROLL_WINDOW, MAX_SCROLL_WINDOW);
    let center = conversation
        .iter()
        .position(|message| message.position >= around)
        .unwrap_or(total.saturating_sub(1));
    let start = center.saturating_sub(window);
    let end = (center + window + 1).min(total);
    let messages = conversation.get(start..end).unwrap_or_default().to_vec();
    Some(view(id, &run, total, messages))
}

fn view(id: &str, run: &RunCheckpoint, total: usize, messages: Vec<SessionMessage>) -> SessionView {
    SessionView {
        id: id.to_string(),
        task: run.task.clone(),
        status: status_label(run.done).to_string(),
        at: run.at,
        total,
        omitted: total - messages.len(),
        messages,
    }
}

fn load_run(runs_dir: &Path, id: &str) -> Option<RunCheckpoint> {
    RunStore::load(&run_path(runs_dir, id)?)
}

fn run_path(runs_dir: &Path, id: &str) -> Option<PathBuf> {
    let valid = id.starts_with(RUN_ID_PREFIX)
        && id
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == RUN_ID_SEPARATOR);
    let path = runs_dir.join(format!("{id}.json"));
    (valid && is_run_file(&path)).then_some(path)
}

fn conversation(run: &RunCheckpoint) -> Vec<SessionMessage> {
    run.messages
        .iter()
        .enumerate()
        .filter(|(_, message)| is_conversation(message))
        .map(|(position, message)| {
            let text = message_text(message);
            SessionMessage {
                position,
                role: message_role(message).to_string(),
                truncated: text.chars().count() > MESSAGE_CHARS,
                text: text.chars().take(MESSAGE_CHARS).collect(),
            }
        })
        .collect()
}
