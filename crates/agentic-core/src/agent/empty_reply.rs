use std::time::{Duration, Instant};

use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::reply_handler::ReplyEffect;
use super::runtime::AgentRuntime;
use super::state::AgentState;
use super::status::set_status;
use crate::guard::{
    EMPTY_REPLY_ACTION, EMPTY_REPLY_DETAIL, EMPTY_REPLY_SWITCH_AFTER, EmptyVerdict, RetryDecision,
};

pub const EMPTY_BUDGET_STOP_STATUS: &str =
    "Berhenti: model terus membalas kosong dan anggaran retry habis";
pub const EMPTY_NO_FALLBACK_STATUS: &str =
    "Berhenti: model membalas kosong dan tidak ada model cadangan";
pub const EMPTY_FALLBACK_LOG: &str =
    "↪ Model membalas kosong berturut-turut — pindah ke model cadangan…";
pub const EMPTY_FALLBACK_DELAY: Duration = Duration::from_secs(1);

const ACTION_KEY_SEPARATOR: &str = ":";
const MODEL_LIST_SEPARATOR: &str = ",";

pub fn apply_empty_reply(
    state: &mut AgentState,
    models: Vec<String>,
    input_tokens: u64,
    now: Instant,
    ui: &dyn AgentUi,
) -> ReplyEffect {
    let action_key = format!(
        "{EMPTY_REPLY_ACTION}{ACTION_KEY_SEPARATOR}{}",
        models.join(MODEL_LIST_SEPARATOR)
    );
    let backoff_ms = match state
        .retry_budget
        .record_attempt(&action_key, EMPTY_REPLY_DETAIL)
    {
        RetryDecision::Retry { backoff_ms, .. } => backoff_ms,
        RetryDecision::Stop { human_summary, .. } => {
            ui.log(&format!("⚠ {human_summary}"));
            return stop_for_empty_reply(state, ui, EMPTY_BUDGET_STOP_STATUS);
        }
    };
    match state.empty_replies.record_empty(input_tokens) {
        EmptyVerdict::RetrySameModel { streak } => {
            ui.log(&format!(
                "⚠ Model membalas kosong ({streak}/{EMPTY_REPLY_SWITCH_AFTER}) — mencoba lagi…"
            ));
            state.pending_at = Some(now + Duration::from_millis(backoff_ms));
            ReplyEffect::Scheduled
        }
        EmptyVerdict::SwitchModel => ReplyEffect::EmptyReplyFallback(models),
    }
}

fn stop_for_empty_reply(state: &mut AgentState, ui: &dyn AgentUi, status: &str) -> ReplyEffect {
    ui.log(&format!("⛔ {status}"));
    state.running = false;
    set_status(state, ui, status);
    ReplyEffect::Stopped
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn switch_after_empty_reply(&mut self, models: Vec<String>, now: Instant) {
        let models = if models.is_empty() {
            self.state.preferred_model.iter().cloned().collect()
        } else {
            models
        };
        for label in models {
            if !self.state.bad_models.contains(&label) {
                self.state.bad_models.push(label);
            }
        }
        self.state.preferred_model = None;
        if !self.llm.has_fallback(&self.state.bad_models) {
            stop_for_empty_reply(&mut self.state, &self.ui, EMPTY_NO_FALLBACK_STATUS);
            return;
        }
        self.ui.log(EMPTY_FALLBACK_LOG);
        self.state.pending_at = Some(now + EMPTY_FALLBACK_DELAY);
    }
}
