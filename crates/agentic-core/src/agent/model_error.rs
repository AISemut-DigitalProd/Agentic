use std::time::{Duration, Instant};

use super::ports::AgentUi;
use super::reply_handler::ReplyEffect;
use super::state::AgentState;
use super::status::set_status;

pub const MAX_MODEL_RETRIES: u32 = 3;
const BACKOFF_BASE_SECS: u64 = 2;
const ALL_FAILED_PREFIX: &str = "All models failed — ";
const FAILURE_SEPARATOR: &str = " | ";
const LABEL_SEPARATOR: &str = ": ";
const BAD_MODEL_MARKERS: [&str; 3] = ["401", "404", "invalid"];
const PAUSED_STATUS: &str = "Paused (model error)";

pub fn apply_model_error(
    state: &mut AgentState,
    error: &str,
    now: Instant,
    ui: &dyn AgentUi,
) -> ReplyEffect {
    record_bad_models(state, error);
    state.model_retries += 1;
    if state.model_retries <= MAX_MODEL_RETRIES {
        let wait_secs =
            BACKOFF_BASE_SECS.saturating_pow(state.model_retries.min(MAX_MODEL_RETRIES));
        ui.log(&format!(
            "⚠ {error} — retrying in {wait_secs}s ({}/{MAX_MODEL_RETRIES})",
            state.model_retries
        ));
        state.pending_at = Some(now + Duration::from_secs(wait_secs));
        return ReplyEffect::Scheduled;
    }
    ui.log(&format!("⚠ {error} — agent paused"));
    state.running = false;
    state.paused = true;
    set_status(state, ui, PAUSED_STATUS);
    ReplyEffect::Stopped
}

fn record_bad_models(state: &mut AgentState, error: &str) {
    let lower = error.to_lowercase();
    if !BAD_MODEL_MARKERS
        .iter()
        .any(|marker| lower.contains(marker))
    {
        return;
    }
    for label in failed_labels(error) {
        if !state.bad_models.iter().any(|known| known == label) {
            state.bad_models.push(label.to_string());
        }
    }
}

fn failed_labels(error: &str) -> impl Iterator<Item = &str> {
    let failures = error.strip_prefix(ALL_FAILED_PREFIX).unwrap_or(error);
    failures
        .split(FAILURE_SEPARATOR)
        .filter_map(|failure| failure.split_once(LABEL_SEPARATOR))
        .map(|(label, _)| label.trim())
        .filter(|label| !label.is_empty())
}
