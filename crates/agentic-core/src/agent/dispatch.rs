use std::time::Instant;

use serde_json::{Value, json};

use super::builtin::builtin_name;
use super::builtin_mcp::{INVALID_MCP_CALL, invalid_mcp_call};
use super::completion::ActionOutcome;
use super::observation::push_observation;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::question::Question;
use super::runtime::AgentRuntime;
use super::status::set_status;
use crate::context::hygiene::{COMPRESS_ABOVE_MESSAGES, KEEP_TAIL_MESSAGES, compress_history};
use crate::tools::{changes_page_state, describe_action, tool_call_to_action};

const MCP_ACTION: &str = "mcp";
const DONE_STATUS: &str = "Done";
const WAITING_STATUS: &str = "Waiting for your reply";
const STOPPED_STATUS: &str = "Stopped";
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
        let Some(call) = self.state.tool_queue.pop_front() else {
            self.advance(now);
            return;
        };
        let action = tool_call_to_action(&call.name, &call.arguments);
        self.state.loaded_tools.insert(call.name);
        self.state.active_tool_call_id = Some(call.id);
        self.execute_action(&action, now);
    }

    pub(super) fn execute_action(&mut self, action: &Value, now: Instant) {
        if self.state.active_tool_call_id.is_none()
            && self.state.messages.len() > COMPRESS_ABOVE_MESSAGES
        {
            compress_history(&mut self.state.messages, KEEP_TAIL_MESSAGES, None);
        }
        let name = builtin_name(action).to_string();
        let guarded = self.state.grants.allow_once.is_none()
            && !UNSUMMARIZED_ACTIONS.contains(&name.as_str());
        if guarded {
            self.state.last_summary = format!("{name} {}", describe_action(action));
            if !self.stagnation_allows(&name, action, now) {
                return;
            }
        }
        self.remember_expectation(&name, action);
        if changes_page_state(&name) {
            self.state.state_changed = true;
        }
        if name == MCP_ACTION && invalid_mcp_call(action) {
            let observation = INVALID_MCP_CALL.to_string();
            self.apply_outcome(ActionOutcome::Continue { observation }, now);
            return;
        }
        if self.held_for_consent(&name, action) {
            return;
        }
        let outcome = match self.try_builtin(action, now) {
            Some(outcome) => outcome,
            None => self.executor.execute(action),
        };
        self.apply_outcome(outcome, now);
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
            self.ui.log(&format!("💭 {short_why}"));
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
                self.ui.log(&format!("✅ {summary}"));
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
                self.ui.log(&format!("⏹ {reason}"));
            }
        }
    }

    fn wait_for_answer(&mut self, question: Question) {
        self.ui.log(&format!("❓ {}", question.text));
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
        self.finish_run(WAITING_STATUS);
    }

    fn finish_run(&mut self, status: &str) {
        self.state.running = false;
        self.state.pending_at = None;
        set_status(&mut self.state, &self.ui, status);
        self.save_run(status == DONE_STATUS);
    }
}
