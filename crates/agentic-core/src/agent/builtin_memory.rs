use serde_json::Value;

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::memory::{MemoryStore, MemoryTarget};

pub const MEMORY_UNAVAILABLE: &str = "Memory store is not configured.";
const DEFAULT_TARGET: &str = "memory";
const DEFAULT_OP: &str = "list";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn remember(&mut self, action: &Value) -> ActionOutcome {
        let text = action["text"].as_str().unwrap_or_default();
        if let Some(memory) = self.memory.as_ref().filter(|_| !text.is_empty()) {
            let _ = memory.add(MemoryTarget::Memory, text);
            self.ui.log(&format!("🧠 diingat: {text}"));
        }
        ActionOutcome::Continue {
            observation: format!("ok: {}", self.state.last_summary),
        }
    }

    pub(super) fn memory_op(&mut self, action: &Value) -> ActionOutcome {
        let op = action["op"].as_str().unwrap_or(DEFAULT_OP);
        let out = match self.memory.as_ref() {
            Some(memory) => run_memory_op(memory, op, action),
            None => MEMORY_UNAVAILABLE.to_string(),
        };
        self.ui.log(&format!("🧠 memory({op}): {out}"));
        ActionOutcome::Continue { observation: out }
    }
}

fn run_memory_op(memory: &MemoryStore, op: &str, action: &Value) -> String {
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
    result.unwrap_or_else(|error| format!("Gagal: {error}"))
}

fn list_entries(memory: &MemoryStore, target: MemoryTarget) -> String {
    let items = memory.list(target);
    if items.is_empty() {
        format!("{} masih kosong.", target.filename())
    } else {
        format!("{}:\n- {}", target.filename(), items.join("\n- "))
    }
}
