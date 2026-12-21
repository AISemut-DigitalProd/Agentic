use std::path::{Path, PathBuf};

use serde_json::Value;

use super::truncate::truncate_head_tail;
use crate::agent::ObservationStore;
use crate::settings::{create_private_dir, write_private};

pub const SPILLOVER_THRESHOLD_CHARS: usize = 16_000;
pub const SPILLOVER_PREVIEW_CHARS: usize = 4_000;
pub const TURN_BUDGET_CHARS: usize = 48_000;
pub const SPILLOVER_DIR: &str = "spillover";
const SPILLOVER_EXTENSION: &str = "txt";
const ASSISTANT_ROLE: &str = "assistant";
const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

pub fn spillover_dir(run_file: Option<&Path>) -> Option<PathBuf> {
    run_file
        .and_then(Path::parent)
        .map(|runs_dir| runs_dir.join(SPILLOVER_DIR))
}

pub fn turn_chars_used(messages: &[Value]) -> usize {
    messages
        .iter()
        .rev()
        .take_while(|message| message["role"] != ASSISTANT_ROLE)
        .filter_map(|message| message["content"].as_str())
        .map(|content| content.chars().count())
        .sum()
}

pub fn spill_tool_result(
    text: String,
    store: &mut ObservationStore,
    dir: Option<&Path>,
    turn_chars_used: usize,
) -> String {
    let total = text.chars().count();
    let remaining = TURN_BUDGET_CHARS.saturating_sub(turn_chars_used);
    let inline_limit = SPILLOVER_THRESHOLD_CHARS.min(remaining.max(SPILLOVER_PREVIEW_CHARS));
    if total <= inline_limit {
        return text;
    }
    let snippet = truncate_head_tail(&text, SPILLOVER_PREVIEW_CHARS.min(remaining));
    let saved = dir.and_then(|dir| write_spill_file(dir, &text));
    let id = store.insert(text);
    spill_message(&id, total, saved.as_deref(), &snippet)
}

fn spill_message(id: &str, total: usize, saved: Option<&Path>, snippet: &str) -> String {
    let location = saved.map_or_else(
        || "Only a truncated snippet is shown.".to_string(),
        |path| format!("Full text saved to: {}.", path.display()),
    );
    format!(
        "[{id}] Tool result too large ({total} chars). {location} Recall it with recall_observation(id=\"{id}\").\n{snippet}"
    )
}

fn write_spill_file(dir: &Path, text: &str) -> Option<PathBuf> {
    let path = dir.join(format!("{:016x}.{SPILLOVER_EXTENSION}", content_hash(text)));
    create_private_dir(dir).ok()?;
    write_private(&path, text).ok()?;
    Some(path)
}

fn content_hash(text: &str) -> u64 {
    text.bytes().fold(FNV_OFFSET_BASIS, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(FNV_PRIME)
    })
}
