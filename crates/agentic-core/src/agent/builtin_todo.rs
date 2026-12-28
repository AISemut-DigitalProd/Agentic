use serde_json::Value;

use super::completion::ActionOutcome;
use super::milestones::{Milestone, MilestoneStatus};
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::todo::{TodoItem, TodoStatus};

const MIRROR_ID_PREFIX: &str = "m";
const WRITE_OP: &str = "write";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn todo(&mut self, action: &Value) -> ActionOutcome {
        let op = action["op"].as_str().unwrap_or("list");
        let observation = if op == WRITE_OP || action["todos"].is_array() {
            self.state.todos.write_from_args(action).to_string()
        } else {
            match op {
                "add" => self.todo_add(action),
                "done" => self.todo_done(action),
                _ => self.todo_list(),
            }
        };
        ActionOutcome::Continue { observation }
    }

    fn todo_add(&mut self, action: &Value) -> String {
        let text = action["text"]
            .as_str()
            .unwrap_or_default()
            .trim()
            .to_string();
        if text.is_empty() {
            return "ok: todo".to_string();
        }
        let milestone = Milestone::new(text.clone(), MilestoneStatus::Pending);
        self.state.milestones.push(milestone);
        let index = self.state.milestones.len() - 1;
        self.mirror_todo(index, &text, TodoStatus::Pending);
        format!("Todo added: {text}")
    }

    fn todo_done(&mut self, action: &Value) -> String {
        let index = action["index"].as_u64().unwrap_or_default() as usize;
        let Some(milestone) = self.state.milestones.get_mut(index) else {
            return format!("Todo #{index} not found.");
        };
        milestone.status = MilestoneStatus::Done;
        let title = milestone.title.clone();
        self.mirror_todo(index, &title, TodoStatus::Completed);
        format!("Todo #{index} completed: {title}")
    }

    fn todo_list(&self) -> String {
        if self.state.milestones.is_empty() {
            return self.listed_store_or_empty();
        }
        self.state
            .milestones
            .iter()
            .enumerate()
            .map(|(i, m)| format!("[{i}] {:?} {}", m.status, m.title))
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn listed_store_or_empty(&self) -> String {
        if self.state.todos.items().is_empty() {
            return "Todo list is empty.".into();
        }
        self.state.todos.result().to_string()
    }

    fn mirror_todo(&mut self, index: usize, content: &str, status: TodoStatus) {
        let item = TodoItem {
            id: format!("{MIRROR_ID_PREFIX}{index}"),
            content: content.to_string(),
            status,
            parent: None,
        };
        self.state.todos.write(vec![item], true);
    }
}
