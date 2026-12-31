mod failure_class;
mod outage;
mod recovery;
mod retry_backoff;

use std::time::{Duration, Instant};

use super::empty_reply::apply_empty_reply;
use super::ports::AgentUi;
use super::reply_handler::ReplyEffect;
use super::state::AgentState;
use super::status::set_status;
use crate::context::hygiene::compress_history;
use crate::guard::is_empty_failure;
use crate::ui_text::{
    self, BILLING_EXHAUSTED_LOG, CONTENT_POLICY_LOG, CONTEXT_COMPRESSED_LOG, CONTEXT_LIMIT_LOG,
    IMAGES_DROPPED_LOG, MODEL_NOT_FOUND_LOG, MODEL_PAUSED_LOG, MODEL_RETRY_LOG,
    PAUSED_MODEL_ERROR_STATUS, QUOTA_EXHAUSTED_LOG, REASONING_STRIPPED_LOG,
};
use failure_class::{
    FAILURE_SEPARATOR, FailureClass, classify_failure, failing_labels, failure_segments,
    retry_after,
};
pub use outage::MAX_MODEL_RETRIES;
use outage::{streak_limit, within_budget};
use recovery::{drop_images, strip_reasoning};
use retry_backoff::jittered_backoff;

const LABEL_SEPARATOR: &str = ": ";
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
    let class = classify_failure(error);
    let brief = brief_model_error(error);
    match class {
        FailureClass::Quota => stop_with_log(state, QUOTA_EXHAUSTED_LOG, &brief, ui),
        FailureClass::Billing => stop_with_log(state, BILLING_EXHAUSTED_LOG, &brief, ui),
        FailureClass::ContentPolicy => stop_with_log(state, CONTENT_POLICY_LOG, &brief, ui),
        FailureClass::ThinkingSignature => {
            if strip_reasoning(&mut state.messages) {
                return retry_soon(state, REASONING_STRIPPED_LOG, now, ui);
            }
            retry_model_error(state, error, now, ui)
        }
        FailureClass::PayloadTooLarge if drop_images(&mut state.messages) => {
            retry_soon(state, IMAGES_DROPPED_LOG, now, ui)
        }
        FailureClass::PayloadTooLarge | FailureClass::ContextOverflow => {
            shorten_history(state, error, now, ui)
        }
        FailureClass::ModelNotFound => {
            ui.log(&ui_text::render(MODEL_NOT_FOUND_LOG, &[("error", &brief)]));
            retry_model_error(state, error, now, ui)
        }
        _ => retry_model_error(state, error, now, ui),
    }
}

fn stop_with_log(
    state: &mut AgentState,
    template: &str,
    brief: &str,
    ui: &dyn AgentUi,
) -> ReplyEffect {
    pause_with_log(state, template, brief, ui);
    ReplyEffect::Stopped
}

fn retry_soon(state: &mut AgentState, log: &str, now: Instant, ui: &dyn AgentUi) -> ReplyEffect {
    ui.log(log);
    state.pending_at = Some(now + COMPRESSED_RETRY);
    ReplyEffect::Scheduled
}

fn shorten_history(
    state: &mut AgentState,
    error: &str,
    now: Instant,
    ui: &dyn AgentUi,
) -> ReplyEffect {
    if compress_history(&mut state.messages, CONTEXT_KEEP_TAIL, None) {
        state.pending_summary = None;
        return retry_soon(state, CONTEXT_COMPRESSED_LOG, now, ui);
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
    state.run_model_retries += 1;
    let backoff = jittered_backoff(state.model_retries);
    let wait = retry_after(error).map_or(backoff, |asked| asked.max(backoff));
    let wait = Duration::from_secs(wait.as_secs().max(1));
    let class = classify_failure(error);
    let affordable = within_budget(
        class,
        state.model_retries,
        state.run_model_retries,
        state.model_retry_waited,
        wait,
    );
    if !affordable {
        return ReplyEffect::ModelGaveUp(error.to_string());
    }
    state.model_retry_waited += wait;
    state.run_model_wait += wait;
    ui.log(&ui_text::render(
        MODEL_RETRY_LOG,
        &[
            ("error", &brief_model_error(error)),
            ("wait_secs", &wait.as_secs().to_string()),
            ("attempt", &state.model_retries.to_string()),
            ("max_retries", &streak_limit(class).to_string()),
        ],
    ));
    state.pending_at = Some(now + wait);
    ReplyEffect::Scheduled
}

pub fn pause_for_model_error(state: &mut AgentState, error: &str, ui: &dyn AgentUi) {
    pause_with_log(state, MODEL_PAUSED_LOG, error, ui);
}

fn pause_with_log(state: &mut AgentState, template: &str, error: &str, ui: &dyn AgentUi) {
    ui.log(&ui_text::render(template, &[("error", error)]));
    state.model_failure = Some(error.to_string());
    state.running = false;
    state.paused = true;
    set_status(state, ui, PAUSED_MODEL_ERROR_STATUS);
}

fn record_bad_models(state: &mut AgentState, error: &str) {
    for label in failing_labels(error, FailureClass::skips_the_failed_model) {
        if !state.bad_models.contains(&label) {
            state.bad_models.push(label);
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

fn failed_labels(error: &str) -> impl Iterator<Item = &str> {
    failure_segments(error)
        .filter_map(|failure| failure.split_once(LABEL_SEPARATOR))
        .map(|(label, _)| label.trim())
        .filter(|label| !label.is_empty())
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod wait_tests;
