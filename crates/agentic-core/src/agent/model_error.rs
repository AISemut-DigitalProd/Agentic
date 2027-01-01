use std::time::{Duration, Instant};

use super::empty_reply::apply_empty_reply;
use super::ports::AgentUi;
use super::reply_handler::ReplyEffect;
use super::state::AgentState;
use super::status::set_status;
use crate::context::hygiene::compress_history;
use crate::guard::is_empty_failure;
use crate::llm::{is_context_or_limit_error, is_quota_exhausted, is_rate_limit_error};
use crate::ui_text::{
    self, CONTEXT_COMPRESSED_LOG, CONTEXT_LIMIT_LOG, MODEL_PAUSED_LOG, MODEL_RETRY_LOG,
    PAUSED_MODEL_ERROR_STATUS, QUOTA_EXHAUSTED_LOG,
};

pub const MAX_MODEL_RETRIES: u32 = 3;
const BACKOFF_BASE_SECS: u64 = 2;
const ALL_FAILED_PREFIX: &str = "All models failed — ";
const FAILURE_SEPARATOR: &str = " | ";
const LABEL_SEPARATOR: &str = ": ";
const BAD_MODEL_MARKERS: [&str; 6] = [
    "401",
    "404",
    "410",
    "invalid",
    "deprecated",
    "unavailable",
];
const UNKNOWN_INPUT_TOKENS: u64 = 0;
const SENTENCE_END: &str = ". ";
const LOG_HINT_START: &str = " (log: ";

const CONTEXT_KEEP_TAIL: usize = 6;
const COMPRESSED_RETRY: Duration = Duration::from_secs(1);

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
    if is_quota_exhausted(error) {
        pause_with_log(state, QUOTA_EXHAUSTED_LOG, &brief_model_error(error), ui);
        return ReplyEffect::Stopped;
    }
    if is_rate_limit_error(error) || !is_context_or_limit_error(error) {
        return retry_model_error(state, error, now, ui);
    }
    if compress_history(&mut state.messages, CONTEXT_KEEP_TAIL, None) {
        state.pending_summary = None;
        ui.log(CONTEXT_COMPRESSED_LOG);
        state.pending_at = Some(now + COMPRESSED_RETRY);
        return ReplyEffect::Scheduled;
    }
    ui.log(&ui_text::render(CONTEXT_LIMIT_LOG, &[("error", error)]));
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
        ui.log(&ui_text::render(
            MODEL_RETRY_LOG,
            &[
                ("error", error),
                ("wait_secs", &wait_secs.to_string()),
                ("attempt", &state.model_retries.to_string()),
                ("max_retries", &MAX_MODEL_RETRIES.to_string()),
            ],
        ));
        state.pending_at = Some(now + Duration::from_secs(wait_secs));
        return ReplyEffect::Scheduled;
    }
    ReplyEffect::ModelGaveUp(error.to_string())
}

pub fn pause_for_model_error(state: &mut AgentState, error: &str, ui: &dyn AgentUi) {
    pause_with_log(state, MODEL_PAUSED_LOG, error, ui);
}

fn pause_with_log(state: &mut AgentState, template: &str, error: &str, ui: &dyn AgentUi) {
    ui.log(&ui_text::render(template, &[("error", error)]));
    state.running = false;
    state.paused = true;
    set_status(state, ui, PAUSED_MODEL_ERROR_STATUS);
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

fn brief_model_error(error: &str) -> String {
    let without_log_hint = error
        .rfind(LOG_HINT_START)
        .map_or(error, |start| &error[..start]);
    failure_segments(without_log_hint)
        .map(first_sentence)
        .collect::<Vec<_>>()
        .join(FAILURE_SEPARATOR)
}

fn first_sentence(text: &str) -> &str {
    let sentence = text.split(SENTENCE_END).next().unwrap_or(text);
    sentence.trim().trim_end_matches('.')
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

#[cfg(test)]
mod tests {
    use super::brief_model_error;

    #[test]
    fn quota_error_keeps_only_the_first_sentence_per_model() {
        let error = "All models failed — OpenRouter Free: Rate limit exceeded: free-models-per-day. Add 10 credits: https://openrouter.ai/settings/credits?utm_source=api (log: /home/u/agentic-ai.log)";
        assert_eq!(
            brief_model_error(error),
            "OpenRouter Free: Rate limit exceeded: free-models-per-day"
        );
    }
}
