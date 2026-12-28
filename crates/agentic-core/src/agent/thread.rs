use std::mem;

use serde_json::Value;

use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::output::AgentOutput;
use crate::threads::prior_messages;
use crate::todo::{TodoSnapshot, TodoStore};

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn thread_messages(&self) -> Vec<Value> {
        if self.state.messages.is_empty() {
            self.thread_history.clone()
        } else {
            self.state.messages.clone()
        }
    }

    pub fn reset_conversation(&mut self) {
        self.stop();
        self.state.messages.clear();
        self.state.task.clear();
        self.thread_history.clear();
        self.outputs.clear();
        self.state.todos = TodoStore::new();
    }

    pub fn thread_todos(&self) -> TodoSnapshot {
        self.state.todos.snapshot()
    }

    pub fn restore_todos(&mut self, snapshot: TodoSnapshot) {
        self.state.todos.restore(snapshot);
    }

    pub fn restore_conversation(&mut self, messages: Vec<Value>, outputs: Vec<AgentOutput>) {
        self.reset_conversation();
        self.thread_history = messages;
        self.outputs = outputs;
    }

    pub(super) fn carry_thread(&mut self, task: &str) -> Vec<Value> {
        let history = if self.state.messages.is_empty() {
            mem::take(&mut self.thread_history)
        } else {
            mem::take(&mut self.state.messages)
        };
        prior_messages(&history, task)
    }
}
