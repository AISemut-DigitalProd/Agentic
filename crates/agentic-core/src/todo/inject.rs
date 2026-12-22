use serde_json::{Value, json};

use super::item::TodoItem;
use super::store::TodoStore;

pub const TODO_INJECTION_HEADER: &str =
    "[Your active task list was preserved across context compression]";
const INDENT: &str = "  ";
const USER_ROLE: &str = "user";

fn has_active_descendant(items: &[TodoItem], id: &str) -> bool {
    items
        .iter()
        .filter(|item| item.parent.as_deref() == Some(id))
        .any(|child| child.status.is_active() || has_active_descendant(items, &child.id))
}

fn depth(items: &[TodoItem], item: &TodoItem) -> usize {
    let mut levels = 0;
    let mut current = item.parent.as_deref();
    while let Some(id) = current {
        levels += 1;
        current = items
            .iter()
            .find(|candidate| candidate.id == id)
            .and_then(|parent| parent.parent.as_deref());
    }
    levels
}

fn line(items: &[TodoItem], item: &TodoItem) -> String {
    format!(
        "{}- {} {}. {} ({})",
        INDENT.repeat(depth(items, item)),
        item.status.marker(),
        item.id,
        item.content,
        item.status.label()
    )
}

pub fn format_for_injection(store: &TodoStore) -> Option<String> {
    let items = store.items();
    let lines: Vec<String> = items
        .iter()
        .filter(|item| item.status.is_active() || has_active_descendant(items, &item.id))
        .map(|item| line(items, item))
        .collect();
    if !items.iter().any(|item| item.status.is_active()) {
        return None;
    }
    Some(format!("{TODO_INJECTION_HEADER}\n{}", lines.join("\n")))
}

fn is_injection(message: &Value) -> bool {
    message["role"] == USER_ROLE
        && message["content"]
            .as_str()
            .is_some_and(|text| text.starts_with(TODO_INJECTION_HEADER))
}

pub fn reinject_todos(messages: &mut Vec<Value>, store: &TodoStore) -> bool {
    messages.retain(|message| !is_injection(message));
    let Some(text) = format_for_injection(store) else {
        return false;
    };
    messages.push(json!({ "role": USER_ROLE, "content": text }));
    true
}
