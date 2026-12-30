use std::time::{Duration, Instant};

use serde_json::json;

use super::completion::CompletionEvent;
use super::model_error::{pause_for_model_error, retry_model_error};
use super::observation::push_observation;
use super::observation_event::Observation;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::reply_handler::{ReplyEffect, apply_reply};
use super::reply_slot::take_slot;
use super::runtime::{AgentRuntime, STALL_TICK_LIMIT};
use crate::ui_text::RETRY_STEP_LOG;
const CONTEXT_HANDOFF: &str = "API/context limit";
const RECOVERY_HANDOFF: &str = "model error recovery";
const MODEL_HANDOFF_DELAY: Duration = Duration::from_secs(3);

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn tick(&mut self, now: Instant) {
        self.expire_script_approval(now);
        self.collect_job_reports(now);
        self.collect_watch_results();
        self.keep_idle_clock_fresh();
        self.background_review_layer();
        if let Ok(event) = self.completions.try_recv() {
            match event {
                CompletionEvent::Observation(observation) => {
                    self.accept_completion(observation, now)
                }
                CompletionEvent::LiveContext(message) => self.accept_live_context(message, now),
                CompletionEvent::Mcp(outcome) => self.accept_mcp(outcome, now),
                CompletionEvent::Code(outcome) => self.accept_code(outcome, now),
                CompletionEvent::Delegate(outcome) => self.accept_delegate(outcome, now),
                CompletionEvent::Fibo(outcome) => self.accept_fibo(outcome, now),
                CompletionEvent::PaperBanana(outcome) => self.accept_paperbanana(outcome, now),
                CompletionEvent::ScriptCall(call) => self.accept_script_call(call),
                CompletionEvent::ScriptApproval(ask) => self.accept_script_approval(ask, now),
                CompletionEvent::CliNotice(notice) => self.accept_cli_notice(notice),
            }
            return;
        }
        if self.state.awaiting_completion {
            self.state.stall = 0;
            return;
        }
        if !self.state.running {
            self.run_curator_check();
            self.run_due_schedule(now);
            return;
        }
        if let Some(reply) = take_slot(&self.state.reply) {
            let effect = apply_reply(&mut self.state, reply, now, &self.ui);
            self.apply_effect(effect, now);
            return;
        }
        if self.state.llm_in_flight {
            self.state.stall = 0;
            return;
        }
        if let Some(due) = self.state.pending_at {
            if now >= due {
                self.run_due_step(now);
            }
            return;
        }
        self.watch_for_stall(now);
    }

    pub(super) fn accept_completion(&mut self, observation: Observation, now: Instant) {
        if self.deliver_script_reply(&observation) {
            return;
        }
        if !self.state.running && !self.state.awaiting_completion {
            return;
        }
        self.state.awaiting_completion = false;
        if observation.verified {
            self.state.verified = true;
        }
        let mut not_before = now.max(observation.not_before);
        match observation.trace {
            Some(trace) => self.note_trace(trace),
            None if observation.failure.is_none() => {
                self.trace_async_observation(&observation.text)
            }
            None => {}
        }
        if let Some(failure) = &observation.failure {
            if !self.retry_failed(&failure.key, &failure.detail, now) {
                return;
            }
            not_before = not_before.max(self.state.pending_at.unwrap_or(now));
        }
        let mut text = observation.text;
        self.flag_injection(&mut text);
        push_observation(&mut self.state, text);
        if !observation.attachments.is_empty() {
            self.state
                .messages
                .push(json!({"role": "user", "content": observation.attachments}));
        }
        self.state.pending_at = Some(not_before);
    }

    fn accept_live_context(&mut self, message: Option<serde_json::Value>, now: Instant) {
        if self.state.collecting == 0 {
            return;
        }
        if let Some(mut message) = message {
            if let Some(content) = message["content"].as_str() {
                let mut content = content.to_string();
                self.flag_injection(&mut content);
                message["content"] = content.into();
            }
            self.state.messages.push(message);
        }
        self.state.collecting -= 1;
        if self.state.collecting == 0 {
            self.state.pending_at = Some(now);
        }
    }

    fn apply_effect(&mut self, effect: ReplyEffect, now: Instant) {
        match effect {
            ReplyEffect::DispatchQueue => {
                self.prefetch_research_batch();
                self.dispatch_next(now);
            }
            ReplyEffect::ExecuteAction(action) => self.execute_action(&action, now),
            ReplyEffect::Scheduled | ReplyEffect::Stopped => {}
            ReplyEffect::ContextLimit(error) => {
                if self.trigger_handoff(None, CONTEXT_HANDOFF, now) {
                    self.state.pending_at = Some(now + MODEL_HANDOFF_DELAY);
                    return;
                }
                let effect = retry_model_error(&mut self.state, &error, now, &self.ui);
                self.apply_effect(effect, now);
            }
            ReplyEffect::ModelGaveUp(error) => {
                if self.trigger_handoff(None, RECOVERY_HANDOFF, now) {
                    self.state.pending_at = Some(now + MODEL_HANDOFF_DELAY);
                    return;
                }
                pause_for_model_error(&mut self.state, &error, &self.ui);
            }
            ReplyEffect::EmptyReplyFallback(models) => self.switch_after_empty_reply(models, now),
        }
    }

    fn run_due_step(&mut self, now: Instant) {
        self.state.stall = 0;
        if self.enforce_tool_loop_halt() {
            return;
        }
        if self.state.tool_queue.is_empty() {
            self.advance(now);
            return;
        }
        self.state.pending_at = None;
        self.dispatch_next(now);
    }

    fn watch_for_stall(&mut self, now: Instant) {
        self.state.stall += 1;
        if self.state.stall <= STALL_TICK_LIMIT {
            return;
        }
        self.state.stall = 0;
        self.ui.log(RETRY_STEP_LOG);
        self.state.pending_at = Some(now);
    }
}
