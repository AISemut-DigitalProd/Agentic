use serde_json::{Value, json};

use super::builder::tool;

pub(super) fn goal_tools() -> Vec<Value> {
    vec![tool(
        "goal_board",
        "Manage long-term goals as a Kanban board. op=create needs title (and optional description). op=add_card needs goal_id and title (optional detail). op=move_card needs goal_id, card_id and column (todo, doing, done, blocked). op=link_evidence needs goal_id, card_id and a recorded replay run_id (optional step). op=list shows all goals and cards. op=delegate_card needs goal_id and card_id: it moves the card to doing and starts a worker whose result moves the card to done or blocked. A goal completes automatically when every card is done.",
        json!({
            "op": { "type": "string", "enum": ["create", "add_card", "move_card", "link_evidence", "list", "delegate_card"] },
            "goal_id": { "type": "string" },
            "card_id": { "type": "string" },
            "title": { "type": "string" },
            "description": { "type": "string" },
            "detail": { "type": "string" },
            "column": { "type": "string", "enum": ["todo", "doing", "done", "blocked"] },
            "run_id": { "type": "string", "description": "Recorded replay run id for op=link_evidence" },
            "step": { "type": "integer", "description": "Optional replay step index" }
        }),
        &["op"],
    )]
}
