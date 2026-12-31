mod step_budget;

use std::time::Instant;

use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use super::state::FIRST_CYCLE;
use super::status::set_status;
use crate::context::hygiene::{
    KEEP_PAGE_CONTEXTS, KEEP_TAIL_MESSAGES, compact_page_observations, compact_tool_results,
    prune_visual_context,
};
use crate::llm::ModelHints;
use crate::ui_text::{
    self, STATUS_JOB_STEP, STATUS_STEP, STEP_LIMIT_LOG, STEP_LIMIT_STATUS, STOPPED_STATUS,
    STREAM_STEP_NOTICE, UNLIMITED_STEPS, WRAP_UP_LOG,
};
pub(super) use step_budget::final_step;
use step_budget::{grace_spent, step_notice, step_phase, wrap_up_step};

const NO_STEP_LIMIT: u32 = 0;
const STEP_LIMIT_HANDOFF: &str = "soft step limit";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn advance(&mut self, now: Instant) {
        let limit = self.state.max_steps;
        if grace_spent(self.state.step, limit) {
            if !self.trigger_handoff(None, STEP_LIMIT_HANDOFF, now) {
                self.pause_for_step_limit();
            }
            return;
        }
        if self.token_budget_spent() {
            self.pause_for_token_budget();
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
        if self.poll_mixture(now) {
            return;
        }
        if self.state.model_retries == 0 {
            self.state.step += 1;
        }
        self.state.pending_at = None;
        let total = if limit == NO_STEP_LIMIT {
            UNLIMITED_STEPS.to_string()
        } else {
            limit.to_string()
        };
        let step = self.state.step;
        let cycle = self.state.cycle;
        let step_text = step.to_string();
        let status = if cycle > FIRST_CYCLE {
            let cycle_text = cycle.to_string();
            ui_text::render(
                STATUS_JOB_STEP,
                &[
                    ("cycle", &cycle_text),
                    ("step", &step_text),
                    ("total", &total),
                ],
            )
        } else {
            ui_text::render(STATUS_STEP, &[("step", &step_text), ("total", &total)])
        };
        set_status(&mut self.state, &self.ui, &status);
        self.save_run(false);
        self.llm.begin_step(step);
        self.ui.stream_notice(&ui_text::render(
            STREAM_STEP_NOTICE,
            &[("step", &step_text)],
        ));
        self.apply_steering();
        self.clean_context();
        self.refresh_system_prompt();
        let mut messages = self.state.messages.clone();
        messages.push(self.runtime_note_message());
        messages.extend(self.step_budget_notice(step, limit));
        self.state.llm_in_flight = true;
        self.llm.set_model_hints(ModelHints {
            skip: self.state.bad_models.clone(),
            preferred: self.state.preferred_model.clone(),
        });
        self.state.rotating_models = self.llm.rotates_models();
        self.llm.set_loaded_tools(self.state.loaded_tools.clone());
        self.llm.set_plan_mode(self.state.plan_mode);
        self.llm.start(messages, self.state.reply.clone());
    }

    fn step_budget_notice(&mut self, step: u32, limit: u32) -> Option<serde_json::Value> {
        let first_wrap_up = self.state.model_retries == 0 && step == wrap_up_step(limit);
        if first_wrap_up && limit > NO_STEP_LIMIT {
            self.ui.log(WRAP_UP_LOG);
        }
        step_notice(step_phase(step, limit))
    }

    fn clean_context(&mut self) {
        let state = &mut self.state;
        prune_visual_context(&mut state.messages);
        compact_page_observations(
            &mut state.messages,
            &mut state.obs_store,
            KEEP_PAGE_CONTEXTS,
        );
        if self.context_compress {
            compact_tool_results(
                &mut state.messages,
                &mut state.obs_store,
                KEEP_TAIL_MESSAGES,
            );
        }
        self.compress_history_layer();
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
