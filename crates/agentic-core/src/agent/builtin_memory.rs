use serde_json::Value;

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::diagnostics::{log_ai_error, path_error};
use crate::memory::{MemoryStore, MemoryTarget};
use crate::ui_text;

pub const MEMORY_SAVE_STAGE: &str = "agent.memory";
pub const MEMORY_UNAVAILABLE: &str = "Memory store is not configured.";
const DEFAULT_TARGET: &str = "memory";
const DEFAULT_OP: &str = "list";
pub(super) const ADD_OP: &str = "add";
const DEDUPE_NOTICE: &str = "semantic dedupe unavailable";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn remember(&mut self, action: &Value) -> ActionOutcome {
        let text = action["text"].as_str().unwrap_or_default();
        let observation = format!("ok: {}", self.state.last_summary);
        let Some(memory) = self.memory.clone().filter(|_| !text.is_empty()) else {
            return ActionOutcome::Continue { observation };
        };
        self.ui.log(&ui_text::render(
            ui_text::MEMORY_RECORDED_LOG,
            &[("text", text)],
        ));
        if let Err(error) = memory.record_episode(text) {
            log_ai_error(
                MEMORY_SAVE_STAGE,
                &path_error(&memory.episode_log_path(), &error),
            );
        }
        let reply = observation.clone();
        let deferred = self.add_memory_async(MemoryTarget::Memory, text, move |result| {
            remember_reply(reply, result)
        });
        if let Some(outcome) = deferred {
            return outcome;
        }
        if let Err(error) = memory.add(MemoryTarget::Memory, text) {
            log_ai_error(
                MEMORY_SAVE_STAGE,
                &path_error(&memory.path(MemoryTarget::Memory), &error),
            );
        }
        ActionOutcome::Continue { observation }
    }

    pub(super) fn memory_op(&mut self, action: &Value) -> ActionOutcome {
        let op = action["op"].as_str().unwrap_or(DEFAULT_OP);
        if op == ADD_OP {
            let target = MemoryTarget::parse(action["target"].as_str().unwrap_or(DEFAULT_TARGET));
            let text = action["text"].as_str().unwrap_or_default();
            let deferred = self.add_memory_async(target, text, |result| {
                result.unwrap_or_else(|error| format!("Failed: {error}"))
            });
            if let Some(outcome) = deferred {
                self.ui.log(&ui_text::render(
                    ui_text::MEMORY_OP_LOG,
                    &[("op", op), ("out", text)],
                ));
                return outcome;
            }
        }
        let out = match self.memory.as_ref() {
            Some(memory) => run_memory_op(memory, op, action),
            None => MEMORY_UNAVAILABLE.to_string(),
        };
        self.ui.log(&ui_text::render(
            ui_text::MEMORY_OP_LOG,
            &[("op", op), ("out", &out)],
        ));
        ActionOutcome::Continue { observation: out }
    }
}

fn remember_reply(observation: String, result: Result<String, String>) -> String {
    match result {
        Ok(saved) if saved.contains(DEDUPE_NOTICE) => format!("{observation} ({saved})"),
        _ => observation,
    }
}

pub(super) fn run_memory_op(memory: &MemoryStore, op: &str, action: &Value) -> String {
    let target = MemoryTarget::parse(action["target"].as_str().unwrap_or(DEFAULT_TARGET));
    let text = action["text"].as_str().unwrap_or_default();
    let old_text = action["old_text"].as_str().unwrap_or_default();
    let result = match op {
        "add" => memory.add(target, text),
        "replace" => memory.replace(target, old_text, text),
        "remove" if old_text.is_empty() => memory.remove(target, text),
        "remove" => memory.remove(target, old_text),
        _ => return list_entries(memory, target),
    };
    result.unwrap_or_else(|error| format!("Failed: {error}"))
}

fn list_entries(memory: &MemoryStore, target: MemoryTarget) -> String {
    let items = memory.list(target);
    if items.is_empty() {
        format!("{} is empty.", target.filename())
    } else {
        format!("{}:\n- {}", target.filename(), items.join("\n- "))
    }
}
