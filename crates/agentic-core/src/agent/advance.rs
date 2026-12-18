use std::time::Instant;

use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use super::state::FIRST_CYCLE;
use super::status::set_status;
use crate::context::hygiene::{
    COMPRESS_ABOVE_MESSAGES, KEEP_PAGE_CONTEXTS, KEEP_TAIL_MESSAGES, MAX_SCREENSHOTS,
    compact_page_observations, compress_history, compress_messages, prune_visual_context,
};
use crate::llm::ModelHints;

const STEP_LIMIT_STATUS: &str = "Paused (step limit)";
const STEP_LIMIT_LOG: &str = "⏸ Step soft limit reached — click Resume to continue.";
const STOPPED_STATUS: &str = "Stopped";
const UNLIMITED_STEPS: &str = "∞";
const NO_STEP_LIMIT: u32 = 0;
const STEP_LIMIT_HANDOFF: &str = "soft step limit";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn advance(&mut self, now: Instant) {
        let limit = self.state.max_steps;
        if limit > NO_STEP_LIMIT && self.state.step >= limit {
            if !self.trigger_handoff(None, STEP_LIMIT_HANDOFF, now) {
                self.pause_for_step_limit();
            }
            return;
        }
        if self.state.collecting > 0 {
            self.state.pending_at = None;
            return;
        }
        if let Err(reason) = self.llm.ready() {
            self.stop_unready(&reason);
            return;
        }
        self.state.step += 1;
        self.state.pending_at = None;
        let total = if limit == NO_STEP_LIMIT {
            UNLIMITED_STEPS.to_string()
        } else {
            limit.to_string()
        };
        let step = self.state.step;
        let cycle = self.state.cycle;
        let status = if cycle > FIRST_CYCLE {
            format!("Job #{cycle} · Step {step}/{total}")
        } else {
            format!("Step {step}/{total}")
        };
        set_status(&mut self.state, &self.ui, &status);
        self.save_run(false);
        self.llm.begin_step(step);
        self.ui
            .stream_notice(&format!("Step {step} — Inspecting page & planning…"));
        self.clean_context();
        self.refresh_system_prompt();
        let mut messages = self.state.messages.clone();
        if self.context_compress {
            messages = compress_messages(messages);
        }
        messages.push(self.runtime_note_message());
        self.state.llm_in_flight = true;
        self.llm.set_model_hints(ModelHints {
            skip: self.state.bad_models.clone(),
            preferred: self.state.preferred_model.clone(),
        });
        self.llm.set_loaded_tools(self.state.loaded_tools.clone());
        self.llm.start(messages, self.state.reply.clone());
    }

    fn clean_context(&mut self) {
        let state = &mut self.state;
        prune_visual_context(&mut state.messages, MAX_SCREENSHOTS);
        compact_page_observations(
            &mut state.messages,
            &mut state.obs_store,
            KEEP_PAGE_CONTEXTS,
        );
        if state.messages.len() > COMPRESS_ABOVE_MESSAGES {
            compress_history(&mut state.messages, KEEP_TAIL_MESSAGES, None);
        }
    }

    fn stop_unready(&mut self, reason: &str) {
        self.state.running = false;
        self.state.pending_at = None;
        self.ui.log(reason);
        self.settle_skills(false);
        set_status(&mut self.state, &self.ui, STOPPED_STATUS);
    }

    fn pause_for_step_limit(&mut self) {
        self.state.running = false;
        self.state.paused = true;
        self.state.pending_at = None;
        self.ui.log(STEP_LIMIT_LOG);
        set_status(&mut self.state, &self.ui, STEP_LIMIT_STATUS);
    }
}
