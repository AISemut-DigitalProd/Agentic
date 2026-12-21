use serde_json::{Map, Value};

use super::builtin_memory::{ADD_OP, MEMORY_UNAVAILABLE, run_memory_op};
use super::extract_json::extract_json;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;

pub const REVIEW_INVALID_LOG: &str = "✕ Balasan tinjauan latar tidak valid, diabaikan.";
pub const REVIEW_NOTHING_LOG: &str = "🔎 Tinjauan latar: tidak ada yang perlu disimpan.";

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
        decision
            .memories
            .iter()
            .for_each(|entry| self.save_review_memory(entry));
        decision.learned.iter().for_each(|entry| {
            self.learn_skill(entry);
        });
        decision.evolved.iter().for_each(|entry| {
            self.evolve_skill(entry);
        });
    }

    fn save_review_memory(&self, entry: &Value) {
        let out = match self.memory.as_ref() {
            Some(memory) => run_memory_op(memory, ADD_OP, &with_add_op(entry)),
            None => MEMORY_UNAVAILABLE.to_string(),
        };
        self.ui.log(&format!("🧠 tinjauan latar → memori: {out}"));
    }
}

fn with_add_op(entry: &Value) -> Value {
    let mut action = entry.clone();
    action[OP_KEY] = ADD_OP.into();
    action
}
