use std::collections::HashSet;

use super::item::{TodoItem, TodoStatus};

pub fn dedupe_keep_last(items: Vec<TodoItem>) -> Vec<TodoItem> {
    let mut seen = HashSet::new();
    let mut kept: Vec<TodoItem> = items
        .into_iter()
        .rev()
        .filter(|item| seen.insert(item.id.clone()))
        .collect();
    kept.reverse();
    kept
}

pub fn sanitize_parents(items: &mut [TodoItem]) {
    let ids: HashSet<String> = items.iter().map(|item| item.id.clone()).collect();
    for item in items.iter_mut() {
        let dangling = item
            .parent
            .as_ref()
            .is_some_and(|parent| parent == &item.id || !ids.contains(parent));
        if dangling {
            item.parent = None;
        }
    }
    break_cycles(items);
}

fn break_cycles(items: &mut [TodoItem]) {
    for start in 0..items.len() {
        if leads_back_to_itself(items, start) {
            items[start].parent = None;
        }
    }
}

fn leads_back_to_itself(items: &[TodoItem], start: usize) -> bool {
    let origin = &items[start].id;
    let mut current = items[start].parent.clone();
    for _ in 0..items.len() {
        let Some(id) = current else {
            return false;
        };
        if &id == origin {
            return true;
        }
        current = items
            .iter()
            .find(|item| item.id == id)
            .and_then(|item| item.parent.clone());
    }
    true
}

pub fn lift_in_progress(items: &mut [TodoItem]) {
    if items.iter().any(|item| item.parent.is_some()) {
        return;
    }
    let Some(active) = items
        .iter()
        .position(|item| item.status == TodoStatus::InProgress)
    else {
        return;
    };
    let Some(earlier) = items[..active]
        .iter()
        .position(|item| item.status == TodoStatus::Pending)
    else {
        return;
    };
    items[earlier..=active].rotate_right(1);
}
