use serde_json::{Value, json};

use super::event::{RecordedEvent, Recording};
use super::selector::Selector;

const SYSTEM_PROMPT: &str = "You turn a recorded browser demonstration into a reusable skill that guides an AI agent. The skill is guidance, not a script: describe intent and robust targets, never rely on exact replay. Secrets are shown as <rahasia>; never invent or reveal them. Replace values that change between runs with {{variable}} placeholders. Answer with one JSON object only.";
const ANSWER_SHAPE: &str = r#"{"name":"short-kebab-name","description":"one sentence","tags":["tag"],"steps":["step text"],"variables":[{"name":"variable_name","description":"what to provide"}],"success_check":"how to confirm the goal was reached"}"#;

pub fn build_messages(recording: &Recording) -> Vec<Value> {
    let user = format!(
        "Start page: {}\n\nRecorded events:\n{}\n\nReturn JSON shaped like:\n{ANSWER_SHAPE}",
        recording.start_url,
        event_lines(&recording.events)
    );
    vec![
        json!({"role": "system", "content": SYSTEM_PROMPT}),
        json!({"role": "user", "content": user}),
    ]
}

fn event_lines(events: &[RecordedEvent]) -> String {
    events
        .iter()
        .enumerate()
        .map(|(index, event)| format!("{}. {}", index + 1, event_line(event)))
        .collect::<Vec<_>>()
        .join("\n")
}

fn event_line(event: &RecordedEvent) -> String {
    let targets = event
        .selectors
        .iter()
        .map(Selector::describe)
        .collect::<Vec<_>>()
        .join(" | ");
    format!(
        "{} target=[{targets}] label=\"{}\" value=\"{}\" page={}",
        event.kind.label(),
        event.label,
        event.value,
        event.url
    )
}
