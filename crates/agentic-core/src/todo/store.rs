use serde_json::{Value, json};

use super::item::{MAX_TODO_ITEMS, TodoItem, TodoStatus};
use super::sanitize::{dedupe_keep_last, lift_in_progress, sanitize_parents};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodoSnapshot {
    pub todos: Vec<TodoItem>,
    pub revision: u64,
}

#[derive(Debug, Default)]
pub struct TodoStore {
    items: Vec<TodoItem>,
    revision: u64,
}

impl TodoStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn items(&self) -> &[TodoItem] {
        &self.items
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn write(&mut self, incoming: Vec<TodoItem>, merge: bool) {
        let combined = if merge {
            self.merged_with(incoming)
        } else {
            incoming
        };
        let mut next = dedupe_keep_last(combined);
        next.truncate(MAX_TODO_ITEMS);
        sanitize_parents(&mut next);
        lift_in_progress(&mut next);
        if next != self.items {
            self.items = next;
            self.revision += 1;
        }
    }

    pub fn finish_in_progress(&mut self) {
        let finished: Vec<TodoItem> = self
            .items
            .iter()
            .filter(|item| item.status == TodoStatus::InProgress)
            .map(|item| TodoItem {
                status: TodoStatus::Completed,
                ..item.clone()
            })
            .collect();
        if !finished.is_empty() {
            self.write(finished, true);
        }
    }

    fn merged_with(&self, incoming: Vec<TodoItem>) -> Vec<TodoItem> {
        let mut combined = self.items.clone();
        for item in incoming {
            match combined.iter_mut().find(|existing| existing.id == item.id) {
                Some(existing) => *existing = item,
                None => combined.push(item),
            }
        }
        combined
    }

    pub fn write_from_args(&mut self, args: &Value) -> Value {
        if let Some(Value::Array(raw)) = args.get("todos") {
            let merge = args.get("merge").and_then(Value::as_bool).unwrap_or(false);
            self.write(raw.iter().map(TodoItem::from_value).collect(), merge);
        }
        self.result()
    }

    pub fn snapshot(&self) -> TodoSnapshot {
        TodoSnapshot {
            todos: self.items.clone(),
            revision: self.revision,
        }
    }

    pub fn restore(&mut self, snapshot: TodoSnapshot) {
        self.items = snapshot.todos;
        self.revision = snapshot.revision;
    }

    pub fn result(&self) -> Value {
        let count = |status: TodoStatus| {
            self.items
                .iter()
                .filter(|item| item.status == status)
                .count()
        };
        json!({
            "todos": self.items,
            "revision": self.revision,
            "summary": {
                "total": self.items.len(),
                "pending": count(TodoStatus::Pending),
                "in_progress": count(TodoStatus::InProgress),
                "completed": count(TodoStatus::Completed),
                "cancelled": count(TodoStatus::Cancelled),
            }
        })
    }
}
