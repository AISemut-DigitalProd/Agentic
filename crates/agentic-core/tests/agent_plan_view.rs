use agentic_core::agent::{Milestone, MilestoneStatus, visible_plan};
use agentic_core::todo::{TodoItem, TodoStatus, TodoStore};

fn todo(id: &str, content: &str, status: TodoStatus) -> TodoItem {
    TodoItem {
        id: id.to_string(),
        content: content.to_string(),
        status,
        parent: None,
    }
}

#[test]
fn todo_list_fills_the_plan_box_when_there_are_no_milestones() {
    let todos = [
        todo("1", "Read the page", TodoStatus::Completed),
        todo("2", "Write the summary", TodoStatus::InProgress),
        todo("3", "Dropped idea", TodoStatus::Cancelled),
        todo("4", "Save the file", TodoStatus::Pending),
    ];
    let plan = visible_plan(&[], &todos);
    assert_eq!(
        plan,
        vec![
            Milestone::new("Read the page", MilestoneStatus::Done),
            Milestone::new("Write the summary", MilestoneStatus::InProgress),
            Milestone::new("Save the file", MilestoneStatus::Pending),
        ]
    );
}

#[test]
fn milestones_take_priority_over_the_todo_list() {
    let milestones = [Milestone::new("Ship it", MilestoneStatus::Pending)];
    let todos = [todo("1", "Other work", TodoStatus::Pending)];
    assert_eq!(visible_plan(&milestones, &todos), milestones.to_vec());
}

#[test]
fn finishing_closes_the_active_todo_and_keeps_pending_ones() {
    let mut store = TodoStore::new();
    store.write(
        vec![
            todo("1", "Open the page", TodoStatus::InProgress),
            todo("2", "Save the file", TodoStatus::Pending),
        ],
        false,
    );
    store.finish_in_progress();
    let statuses: Vec<TodoStatus> = store.items().iter().map(|item| item.status).collect();
    assert_eq!(statuses, vec![TodoStatus::Completed, TodoStatus::Pending]);
}
