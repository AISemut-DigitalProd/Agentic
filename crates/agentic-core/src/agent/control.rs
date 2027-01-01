use std::mem;
use std::time::Instant;

use serde_json::{Value, json};

use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::{AgentRuntime, RUNNING_STATUS};
use super::state::AgentState;
use super::status::set_status;
use crate::ui_text::{self, CHAT_ECHO_LOG, PAUSED_STATUS, STOPPED_STATUS};
pub use crate::ui_text::{PAUSED_LOG, RESUMED_LOG, STOPPED_LOG};

const CONFIRM_WORDS: [&str; 6] = ["ya", "yes", "lanjut", "ok", "oke", "boleh"];

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn chat(&mut self, extra_context: &str, text: &str, now: Instant) {
        let text = text.trim();
        if text.is_empty() && !self.has_attached_image() {
            return;
        }
        if let Some(question) = self.state.question.take() {
            self.state
                .messages
                .push(json!({"role": "user", "content": question.answer_message(text)}));
            self.state.running = true;
            self.state.pending_at = Some(now);
            self.ui
                .log(&ui_text::render(CHAT_ECHO_LOG, &[("text", text)]));
            set_status(&mut self.state, &self.ui, RUNNING_STATUS);
            return;
        }
        if self.state.pending_approval.is_some() {
            if CONFIRM_WORDS.contains(&text.to_ascii_lowercase().as_str()) {
                self.allow_pending(false, now);
            }
            return;
        }
        if self.parental_refuses_prompt(text) {
            return;
        }
        self.ui
            .log(&ui_text::render(CHAT_ECHO_LOG, &[("text", text)]));
        let extra_context = self.parental_context(extra_context);
        self.start(&extra_context, text, now);
    }

    pub fn accepts_question_id(&self, question_id: Option<u64>) -> bool {
        question_id == self.state.question.as_ref().map(|_| self.state.question_id)
    }

    pub fn awaits_reply(&self) -> bool {
        self.state.question.is_some() || self.state.pending_approval.is_some()
    }

    pub fn pause(&mut self) {
        if !self.state.running {
            return;
        }
        self.state.running = false;
        self.state.paused = true;
        self.state.pending_at = None;
        self.ui.log(PAUSED_LOG);
        set_status(&mut self.state, &self.ui, PAUSED_STATUS);
        self.save_run(false);
    }

    pub fn resume(&mut self, now: Instant) {
        let resumable = self.state.pending_approval.is_none()
            && (self.state.paused || (!self.state.running && !self.state.messages.is_empty()));
        if !resumable {
            return;
        }
        self.state.paused = false;
        self.state.running = true;
        self.state.model_retries = 0;
        if self.state.cycle >= self.continuation.cycle_limit() {
            self.state.cycle = super::state::FIRST_CYCLE;
        }
        self.state.tool_loop.reset();
        self.state.retry_budget.reset();
        self.state.blocked_sources = 0;
        self.state.empty_replies.reset();
        self.state.handoff_notice = None;
        self.state.run_input_tokens = 0;
        self.state.run_output_tokens = 0;
        self.ui.log(RESUMED_LOG);
        set_status(&mut self.state, &self.ui, RUNNING_STATUS);
        self.state.pending_at = Some(now);
    }

    pub fn toggle_pause(&mut self, now: Instant) {
        if self.state.messages.is_empty() {
            self.resume_latest_run(now);
        } else if self.state.running {
            self.pause();
        } else {
            self.resume(now);
        }
    }

    pub fn stop(&mut self) {
        let active = self.state.running
            || self.state.paused
            || self.state.question.is_some()
            || self.state.pending_approval.is_some();
        self.llm.cancel_in_flight();
        if let Some(code) = &self.code {
            code.cancel_active();
        }
        if active {
            self.save_run(false);
            self.thread_history = self.thread_messages();
            self.run_serial = self.run_serial.wrapping_add(1);
            self.state = AgentState {
                max_steps: self.state.max_steps,
                todos: mem::take(&mut self.state.todos),
                ..AgentState::default()
            };
            self.ui.log(STOPPED_LOG);
            set_status(&mut self.state, &self.ui, STOPPED_STATUS);
        }
        self.state.reply = Default::default();
    }

    pub fn hydrate_payload(&self) -> Value {
        let pending = self.state.pending_approval.as_ref();
        json!({
            "status": self.state.status_text,
            "running": self.state.running,
            "paused": self.state.paused,
            "question": self.question_payload(),
            "milestones": self.state.milestones,
            "cycle": self.state.cycle,
            "handoffNotice": self.state.handoff_notice,
            "pending": pending.map(|p| p.detail()),
            "pendingArguments": pending.map_or(Value::Null, |p| p.arguments_preview()),
            "pendingSummary": pending.map_or(Value::Null, |p| p.summary()),
            "canRememberApproval": pending.is_some(),
            "outputs": self.outputs,
            "estop": self.estop_engaged(),
        })
    }

    fn question_payload(&self) -> Value {
        self.state
            .question
            .as_ref()
            .map_or(Value::Null, |question| {
                json!({
                    "id": self.state.question_id,
                    "text": question.text,
                    "choices": question.choices,
                })
            })
    }
}
