use serde_json::{Value, json};

use super::types::{Card, Goal};
use crate::delegate::{CardRef, DelegateBrief, append_output_contract, worker_messages};

pub const CARD_ROLE: &str = "goal-card-worker";
const REPORT_INSTRUCTION: &str = "Finish with a JSON object: {\"summary\": string, \"completed\": boolean, \"blocked_reason\": string}. Set completed to false and explain in blocked_reason if you could not finish.";

pub fn card_brief(goal: &Goal, card: &Card) -> DelegateBrief {
    DelegateBrief {
        goal: card.title.clone(),
        role: CARD_ROLE.to_string(),
        context: card_context(goal, card),
        url: String::new(),
        worker: Some(card.id.clone()),
        card: Some(CardRef {
            goal_id: goal.id.clone(),
            card_id: card.id.clone(),
        }),
    }
}

pub fn delegated_card_brief(goal: &Goal, card: &Card) -> DelegateBrief {
    let mut brief = card_brief(goal, card);
    brief.context = format!("{}\n\n{REPORT_INSTRUCTION}", brief.context);
    brief
}

pub fn card_output_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "summary": {"type": "string"},
            "completed": {"type": "boolean"},
            "blocked_reason": {"type": "string"}
        },
        "required": ["summary", "completed"]
    })
}

pub fn card_worker_messages(goal: &Goal, card: &Card, contracted: bool) -> Vec<Value> {
    let mut messages = worker_messages(&card_brief(goal, card), None);
    if contracted {
        append_output_contract(&mut messages, &card_output_schema());
    }
    messages
}

fn card_context(goal: &Goal, card: &Card) -> String {
    let mut lines = vec![format!("Long-term goal: {}", goal.title)];
    if !goal.description.is_empty() {
        lines.push(format!("Goal description: {}", goal.description));
    }
    if !card.detail.is_empty() {
        lines.push(format!("Card detail: {}", card.detail));
    }
    for link in &card.evidence {
        lines.push(match link.step {
            Some(step) => format!("Prior evidence: run {} step {step}", link.run_id),
            None => format!("Prior evidence: run {}", link.run_id),
        });
    }
    lines.join("\n")
}
