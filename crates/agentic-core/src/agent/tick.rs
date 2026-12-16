use std::time::Instant;

use super::completion::CompletionEvent;
use super::observation::push_observation;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::reply_handler::{ReplyEffect, apply_reply};
use super::reply_slot::take_slot;
use super::runtime::{AgentRuntime, STALL_TICK_LIMIT};

const RETRY_STEP_LOG: &str = "↻ retrying step";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn tick(&mut self, now: Instant) {
        if let Ok(CompletionEvent::Observation { text }) = self.completions.try_recv() {
            self.state.awaiting_completion = false;
            push_observation(&mut self.state, text);
            self.state.pending_at = Some(now);
            return;
        }
        if self.state.awaiting_completion {
            self.state.stall = 0;
            return;
        }
        if !self.state.running {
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

    fn apply_effect(&mut self, effect: ReplyEffect, now: Instant) {
        match effect {
            ReplyEffect::DispatchQueue => self.dispatch_next(now),
            ReplyEffect::ExecuteAction(action) => self.execute_action(&action, now),
            ReplyEffect::Scheduled | ReplyEffect::Stopped => {}
        }
    }

    fn run_due_step(&mut self, now: Instant) {
        self.state.stall = 0;
        if self.state.tool_queue.is_empty() {
            self.advance();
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
