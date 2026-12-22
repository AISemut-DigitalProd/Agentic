use std::time::Instant;

use serde_json::{Value, json};

use super::builtin::builtin_name;
use super::completion::ActionOutcome;
use super::observation::push_observation;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::question::Question;
use super::runtime::AgentRuntime;
use super::status::set_status;
use crate::approval::refuse_credential_entry;
use crate::tool_registry::{Admission, ToolRegistry};
use crate::tools::{changes_page_state, describe_action, tool_call_to_action};
use crate::ui_text::{
    self, DISPATCH_DONE_LOG, DISPATCH_QUESTION_LOG, DISPATCH_STOP_LOG, DISPATCH_WHY_LOG,
    DONE_STATUS, STOPPED_STATUS, WAITING_REPLY_STATUS,
};

const SKIPPED_FOR_QUESTION: &str =
    "Skipped while awaiting the user's answer. Reconsider after the reply.";
const EXPECT_CHARS: usize = 240;
const WHY_CHARS: usize = 140;
const EXPECT_KEEPERS: [&str; 2] = ["note", "milestone_update"];
const UNSUMMARIZED_ACTIONS: [&str; 6] = [
    "plan",
    "milestone_update",
    "need_continuation",
    "done",
    "wait_for",
    "ask_user",
];

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn dispatch_next(&mut self, now: Instant) {
        if self.dispatch_parallel_reads(now) {
            return;
        }
        let Some(action) = self.take_next_call() else {
            self.advance(now);
            return;
        };
        self.execute_action(&action, now);
    }

    pub(super) fn take_next_call(&mut self) -> Option<Value> {
        let call = self.state.tool_queue.pop_front()?;
        let action = tool_call_to_action(&call.name, &call.arguments);
        self.state.loaded_tools.insert(call.name);
        self.state.active_tool_call_id = Some(call.id);
        Some(action)
    }

    pub(super) fn execute_action(&mut self, action: &Value, now: Instant) {
        let name = builtin_name(action).to_string();
        if !self.admit_action(&name, action, now) {
            return;
        }
        let outcome = match self.try_builtin(action, now) {
            Some(outcome) => outcome,
            None => self.executor.execute(action),
        };
        self.apply_outcome(outcome, now);
    }

    pub(super) fn admit_action(&mut self, name: &str, action: &Value, now: Instant) -> bool {
        self.state.tool_loop.clear_pending();
        let guarded =
            self.state.grants.allow_once.is_none() && !UNSUMMARIZED_ACTIONS.contains(&name);
        if guarded {
            self.state.last_summary = format!("{name} {}", describe_action(action));
            if !self.tool_loop_allows(name, action, now) {
                return false;
            }
        }
        self.remember_expectation(name, action);
        if changes_page_state(name) {
            self.state.state_changed = true;
        }
        if let Admission::Rejected(rejection) = ToolRegistry::builtin().admit(name, action) {
            ToolRegistry::builtin().audit_rejection(&self.approvals, &rejection);
            let observation = rejection.message;
            self.apply_outcome(ActionOutcome::Continue { observation }, now);
            return false;
        }
        if let Some(refusal) = refuse_credential_entry(name, action) {
            let observation = refusal.to_string();
            self.apply_outcome(ActionOutcome::Continue { observation }, now);
            return false;
        }
        !self.held_for_consent(name, action)
    }

    fn remember_expectation(&mut self, name: &str, action: &Value) {
        let expect = action["expect"].as_str().map(str::trim).unwrap_or_default();
        if !expect.is_empty() {
            self.state.last_expect = Some(expect.chars().take(EXPECT_CHARS).collect());
        } else if !EXPECT_KEEPERS.contains(&name) {
            self.state.last_expect = None;
        }
        let why = action["why"].as_str().map(str::trim).unwrap_or_default();
        if !why.is_empty() {
            let short_why: String = why.chars().take(WHY_CHARS).collect();
            self.ui
                .log(&ui_text::render(DISPATCH_WHY_LOG, &[("why", &short_why)]));
        }
    }

    pub(super) fn apply_outcome(&mut self, outcome: ActionOutcome, now: Instant) {
        match outcome {
            ActionOutcome::Continue { mut observation } => {
                self.flag_injection(&mut observation);
                push_observation(&mut self.state, observation);
                self.state.pending_at = Some(now);
            }
            ActionOutcome::Wait {
                mut observation,
                delay,
            } => {
                self.flag_injection(&mut observation);
                push_observation(&mut self.state, observation);
                self.state.pending_at = Some(now + delay);
            }
            ActionOutcome::Async => {
                self.state.awaiting_completion = true;
                self.launch_queued_delegate(now);
            }
            ActionOutcome::Handled => {}
            ActionOutcome::Done { summary } => {
                self.settle_skills(true);
                self.reflect_on_done();
                if self.state.active_tool_call_id.is_some() {
                    push_observation(&mut self.state, format!("ok: done {summary}"));
                }
                self.finish_run(DONE_STATUS);
                self.ui.log(&ui_text::render(
                    DISPATCH_DONE_LOG,
                    &[("summary", &summary)],
                ));
            }
            ActionOutcome::AskUser { question } => self.wait_for_answer(question),
            ActionOutcome::Pause {
                observation,
                status,
            } => {
                push_observation(&mut self.state, observation);
                self.state.paused = true;
                self.finish_run(&status);
            }
            ActionOutcome::Stop { reason } => {
                self.settle_skills(false);
                self.finish_run(STOPPED_STATUS);
                self.ui
                    .log(&ui_text::render(DISPATCH_STOP_LOG, &[("reason", &reason)]));
            }
        }
    }

    fn wait_for_answer(&mut self, question: Question) {
        self.ui.log(&ui_text::render(
            DISPATCH_QUESTION_LOG,
            &[("question", &question.text)],
        ));
        let payload = serde_json::to_string(&question).unwrap_or_default();
        push_observation(
            &mut self.state,
            format!("Waiting for the user's reply to {payload}"),
        );
        while let Some(call) = self.state.tool_queue.pop_front() {
            self.state.messages.push(json!({
                "role": "tool", "tool_call_id": call.id, "content": SKIPPED_FOR_QUESTION
            }));
        }
        self.state.question_id = self.state.question_id.wrapping_add(1);
        self.state.question = Some(question);
        self.finish_run(WAITING_REPLY_STATUS);
    }

    fn finish_run(&mut self, status: &str) {
        self.state.running = false;
        self.state.pending_at = None;
        set_status(&mut self.state, &self.ui, status);
        self.save_run(status == DONE_STATUS);
    }
}
