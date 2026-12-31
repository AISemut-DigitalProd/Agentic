use agentic_core::checkpoint::RunStore;
use agentic_core::context::hygiene::{
    KEEP_TAIL_MESSAGES, compress_history, estimate_history_tokens,
};
use agentic_core::settings::AppPaths;

pub const NOTHING_TO_COMPACT: &str = "nothing to compact: history is too short";
const UNKNOWN_RUN: &str = "no saved run with id: ";
const UNREADABLE_RUN: &str = "cannot read saved run: ";

pub fn compact_run(store: &RunStore, run_id: &str) -> Result<String, String> {
    let path = store
        .path_for_id(run_id)
        .ok_or_else(|| format!("{UNKNOWN_RUN}{run_id}"))?;
    let mut checkpoint =
        RunStore::load(&path).ok_or_else(|| format!("{UNREADABLE_RUN}{run_id}"))?;
    let messages_before = checkpoint.messages.len();
    let tokens_before = estimate_history_tokens(&checkpoint.messages);
    if !compress_history(&mut checkpoint.messages, KEEP_TAIL_MESSAGES, None) {
        return Ok(NOTHING_TO_COMPACT.to_string());
    }
    store
        .save(&path, &checkpoint)
        .map_err(|error| error.to_string())?;
    Ok(format!(
        "compacted {run_id}: messages {messages_before} -> {}, estimated tokens {tokens_before} -> {}",
        checkpoint.messages.len(),
        estimate_history_tokens(&checkpoint.messages),
    ))
}

pub fn run_compact(paths: &AppPaths, run_id: &str) -> Result<String, String> {
    compact_run(&RunStore::at(paths.runs_dir()), run_id)
}
