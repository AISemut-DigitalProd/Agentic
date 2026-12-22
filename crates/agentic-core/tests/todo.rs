use agentic_core::todo::{
    MAX_TODO_CONTENT_CHARS, MAX_TODO_ITEMS, TODO_INJECTION_HEADER, TRUNCATION_MARKER, TodoItem,
    TodoStatus, TodoStore, format_for_injection,
};
use serde_json::{Value, json};

fn item(id: &str, status: &str) -> Value {
    json!({ "id": id, "content": format!("task {id}"), "status": status })
}

fn store_with(raw: Vec<Value>) -> TodoStore {
    let mut store = TodoStore::new();
    store.write_from_args(&json!({ "todos": raw }));
    store
}

#[test]
fn revision_bumps_only_on_change() {
    let mut store = store_with(vec![item("1", "pending")]);
    assert_eq!(store.revision(), 1);
    store.write_from_args(&json!({ "todos": [item("1", "pending")] }));
    assert_eq!(store.revision(), 1);
    store.write_from_args(&json!({ "todos": [item("1", "completed")] }));
    assert_eq!(store.revision(), 2);
}

#[test]
fn merge_updates_by_id_and_appends() {
    let mut store = store_with(vec![item("1", "pending"), item("2", "pending")]);
    store.write_from_args(
        &json!({ "merge": true, "todos": [item("2", "completed"), item("3", "pending")] }),
    );
    let statuses: Vec<_> = store
        .items()
        .iter()
        .map(|entry| (entry.id.as_str(), entry.status))
        .collect();
    assert_eq!(
        statuses,
        vec![
            ("1", TodoStatus::Pending),
            ("2", TodoStatus::Completed),
            ("3", TodoStatus::Pending)
        ]
    );
}

#[test]
fn duplicate_ids_keep_the_last() {
    let store = store_with(vec![item("1", "pending"), item("1", "completed")]);
    assert_eq!(store.items().len(), 1);
    assert_eq!(store.items()[0].status, TodoStatus::Completed);
}

#[test]
fn missing_fields_get_defaults() {
    let store = store_with(vec![json!({ "status": "weird" })]);
    let only = &store.items()[0];
    assert_eq!(only.id, "?");
    assert_eq!(only.content, "(no description)");
    assert_eq!(only.status, TodoStatus::Pending);
}

#[test]
fn long_content_and_item_count_are_capped() {
    let long = json!({ "id": "1", "content": "x".repeat(MAX_TODO_CONTENT_CHARS + 10) });
    let store = store_with(vec![long]);
    assert!(store.items()[0].content.ends_with(TRUNCATION_MARKER));
    let many: Vec<_> = (0..MAX_TODO_ITEMS + 5)
        .map(|n| item(&n.to_string(), "pending"))
        .collect();
    assert_eq!(store_with(many).items().len(), MAX_TODO_ITEMS);
}

#[test]
fn dangling_and_cyclic_parents_are_dropped() {
    let store = store_with(vec![
        json!({ "id": "a", "content": "a", "parent": "ghost" }),
        json!({ "id": "b", "content": "b", "parent": "c" }),
        json!({ "id": "c", "content": "c", "parent": "b" }),
    ]);
    let cycle_broken = store
        .items()
        .iter()
        .filter(|entry| entry.parent.is_some())
        .count();
    assert_eq!(store.items()[0].parent, None);
    assert_eq!(cycle_broken, 1);
}

#[test]
fn in_progress_moves_ahead_of_pending() {
    let store = store_with(vec![item("1", "pending"), item("2", "in_progress")]);
    assert_eq!(store.items()[0].id, "2");
}

#[test]
fn injection_lists_only_active_items() {
    let store = store_with(vec![
        item("1", "completed"),
        item("2", "pending"),
        item("3", "cancelled"),
    ]);
    let text = format_for_injection(&store).unwrap();
    assert!(text.starts_with(TODO_INJECTION_HEADER));
    assert!(text.contains("- [ ] 2. task 2 (pending)"));
    assert!(!text.contains("task 1"));
    assert!(!text.contains("task 3"));
}

#[test]
fn injection_is_none_when_nothing_active() {
    assert!(format_for_injection(&TodoStore::new()).is_none());
    assert!(format_for_injection(&store_with(vec![item("1", "completed")])).is_none());
}

#[test]
fn injection_keeps_parent_of_active_child_indented() {
    let store = store_with(vec![
        json!({ "id": "p", "content": "parent", "status": "completed" }),
        json!({ "id": "c", "content": "child", "status": "in_progress", "parent": "p" }),
    ]);
    let text = format_for_injection(&store).unwrap();
    assert!(text.contains("- [x] p. parent (completed)"));
    assert!(text.contains("  - [>] c. child (in_progress)"));
}

#[test]
fn restore_keeps_revision() {
    let source = store_with(vec![item("1", "pending")]);
    let mut target = TodoStore::new();
    target.restore(source.snapshot());
    assert_eq!(target.revision(), source.revision());
    assert_eq!(target.items(), source.items());
}

#[test]
fn result_reports_summary_counts() {
    let store = store_with(vec![item("1", "pending"), item("2", "completed")]);
    let result = store.result();
    assert_eq!(result["summary"]["total"], 2);
    assert_eq!(result["summary"]["pending"], 1);
    assert_eq!(result["summary"]["completed"], 1);
    assert_eq!(result["revision"], 1);
}

#[test]
fn item_round_trips_through_serde() {
    let parsed = TodoItem::from_value(&item("1", "cancelled"));
    let back: TodoItem = serde_json::from_value(serde_json::to_value(&parsed).unwrap()).unwrap();
    assert_eq!(parsed, back);
}
