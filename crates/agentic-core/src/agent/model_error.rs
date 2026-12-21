use std::time::{Duration, Instant};

use super::empty_reply::apply_empty_reply;
use super::ports::AgentUi;
use super::reply_handler::ReplyEffect;
use super::state::AgentState;
use super::status::set_status;
use crate::context::hygiene::compress_history;
use crate::guard::is_empty_failure;
use crate::llm::is_context_or_limit_error;

pub const MAX_MODEL_RETRIES: u32 = 3;
const BACKOFF_BASE_SECS: u64 = 2;
const ALL_FAILED_PREFIX: &str = "All models failed — ";
const FAILURE_SEPARATOR: &str = " | ";
const LABEL_SEPARATOR: &str = ": ";
const BAD_MODEL_MARKERS: [&str; 3] = ["401", "404", "invalid"];
const PAUSED_STATUS: &str = "Paused (model error)";
const UNKNOWN_INPUT_TOKENS: u64 = 0;

const CONTEXT_KEEP_TAIL: usize = 6;
const COMPRESSED_RETRY: Duration = Duration::from_secs(1);
const COMPRESSED_LOG: &str = "🗜 Konteks terlalu panjang — meringkas riwayat lalu mencoba lagi…";

pub fn apply_model_error(
    state: &mut AgentState,
    error: &str,
    now: Instant,
    ui: &dyn AgentUi,
) -> ReplyEffect {
    if failure_segments(error).all(is_empty_failure) {
        let models = failed_labels(error).map(str::to_string).collect();
        return apply_empty_reply(state, models, UNKNOWN_INPUT_TOKENS, now, ui);
    }
    if !is_context_or_limit_error(error) {
        return retry_model_error(state, error, now, ui);
    }
    if compress_history(&mut state.messages, CONTEXT_KEEP_TAIL, None) {
        state.pending_summary = None;
        ui.log(COMPRESSED_LOG);
        state.pending_at = Some(now + COMPRESSED_RETRY);
        return ReplyEffect::Scheduled;
    }
    ui.log(&format!(
        "⚠ Limit API/konteks terdeteksi ({error}) — memicu Auto-Handoff…"
    ));
    ReplyEffect::ContextLimit(error.to_string())
}

pub fn retry_model_error(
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
    ReplyEffect::ModelGaveUp(error.to_string())
}

pub fn pause_for_model_error(state: &mut AgentState, error: &str, ui: &dyn AgentUi) {
    ui.log(&format!("⚠ {error} — agent paused"));
    state.running = false;
    state.paused = true;
    set_status(state, ui, PAUSED_STATUS);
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

fn failure_segments(error: &str) -> impl Iterator<Item = &str> {
    error
        .strip_prefix(ALL_FAILED_PREFIX)
        .unwrap_or(error)
        .split(FAILURE_SEPARATOR)
}

fn failed_labels(error: &str) -> impl Iterator<Item = &str> {
    failure_segments(error)
        .filter_map(|failure| failure.split_once(LABEL_SEPARATOR))
        .map(|(label, _)| label.trim())
        .filter(|label| !label.is_empty())
}
