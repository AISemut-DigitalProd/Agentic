use serde_json::{Map, Value};

use super::builtin_memory::{ADD_OP, MEMORY_UNAVAILABLE, run_memory_op};
use super::completion::ActionOutcome;
use super::extract_json::extract_json;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::tools::ACTION_KEY;
use crate::ui_text::{self, REVIEW_MEMORY_LOG};
pub use crate::ui_text::{REVIEW_INVALID_LOG, REVIEW_NOTHING_LOG};

const MEMORY_KEY: &str = "memory";
const LEARN_KEY: &str = "learn_skill";
const EVOLVE_KEY: &str = "evolve_skill";
const OP_KEY: &str = "op";

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ReviewDecision {
    pub memories: Vec<Value>,
    pub learned: Vec<Value>,
    pub evolved: Vec<Value>,
}

impl ReviewDecision {
    pub fn is_empty(&self) -> bool {
        self.memories.is_empty() && self.learned.is_empty() && self.evolved.is_empty()
    }
}

pub fn parse_review(text: &str) -> Option<ReviewDecision> {
    let value = extract_json(text)?;
    let object = value.as_object()?;
    Some(ReviewDecision {
        memories: entries(object, MEMORY_KEY)?,
        learned: entries(object, LEARN_KEY)?,
        evolved: entries(object, EVOLVE_KEY)?,
    })
}

fn entries(object: &Map<String, Value>, key: &str) -> Option<Vec<Value>> {
    let Some(value) = object.get(key) else {
        return Some(Vec::new());
    };
    let items = value.as_array()?;
    items.iter().all(Value::is_object).then(|| items.clone())
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn apply_review_reply(&mut self, text: &str) {
        let Some(decision) = parse_review(text) else {
            self.ui.log(REVIEW_INVALID_LOG);
            return;
        };
        if decision.is_empty() {
            self.ui.log(REVIEW_NOTHING_LOG);
            return;
        }
        self.safeguards.background_writes = true;
        decision
            .memories
            .iter()
            .for_each(|entry| self.save_review_memory(entry));
        decision
            .learned
            .iter()
            .for_each(|entry| self.review_skill_write(LEARN_KEY, entry));
        decision
            .evolved
            .iter()
            .for_each(|entry| self.review_skill_write(EVOLVE_KEY, entry));
        self.safeguards.background_writes = false;
    }

    fn save_review_memory(&mut self, entry: &Value) {
        let action = named_action(MEMORY_KEY, entry, Some(ADD_OP));
        let out = match self.guard_write(MEMORY_KEY, &action) {
            Ok(clean) => self.apply_review_memory(&clean),
            Err(outcome) => outcome_text(outcome),
        };
        self.ui
            .log(&ui_text::render(REVIEW_MEMORY_LOG, &[("out", &out)]));
    }

    fn apply_review_memory(&self, action: &Value) -> String {
        match self.memory.as_ref() {
            Some(memory) => run_memory_op(memory, ADD_OP, action),
            None => MEMORY_UNAVAILABLE.to_string(),
        }
    }

    fn review_skill_write(&mut self, tool: &str, entry: &Value) {
        let action = named_action(tool, entry, None);
        let Ok(clean) = self.guard_write(tool, &action) else {
            return;
        };
        if tool == LEARN_KEY {
            self.learn_skill(&clean);
        } else {
            self.evolve_skill(&clean);
        }
    }
}

fn named_action(tool: &str, entry: &Value, op: Option<&str>) -> Value {
    let mut action = entry.clone();
    action[ACTION_KEY] = tool.into();
    if let Some(op) = op {
        action[OP_KEY] = op.into();
    }
    action
}

fn outcome_text(outcome: ActionOutcome) -> String {
    match outcome {
        ActionOutcome::Continue { observation } => observation,
        _ => String::new(),
    }
}
