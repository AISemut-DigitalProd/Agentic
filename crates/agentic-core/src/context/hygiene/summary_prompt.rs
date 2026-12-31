use serde_json::{Value, json};

use super::SUMMARY_HEADER;

const SUMMARY_TEMPLATE: &str = "Use exactly these sections, in this order, every one of them mandatory (write \"none\" when a section has nothing):\n## Objective\n## Requirements\n## Decisions\n## Done\n## Active Work\n## Blocked\n## Next Move\n## Files and URLs\nRules: preserve exact paths, URLs, numbers, names, form inputs and error strings; keep every still-relevant [obs#N] ID; carry forward only requests that are still unanswered; do not add new facts; no opening paragraph.";
const FRESH_INSTRUCTIONS: &str = "Summarize the following agent work history into a handoff note for the same agent, in the same language as the task.";
const UPDATE_INSTRUCTIONS: &str = "Update the previous summary with the new messages, in the same language as the task: keep what is still true, mark finished work as done, drop what no longer matters, and add what is new. Return the full updated summary, not a diff.";
const PREVIOUS_SUMMARY_LABEL: &str = "previous summary:";
const NEW_MESSAGES_LABEL: &str = "new messages:";
const LINE_CAP_CHARS: usize = 600;
const TRANSCRIPT_CAP_CHARS: usize = 32_000;

pub fn summary_request(middle: &[Value]) -> Vec<Value> {
    let (previous, recent) = split_previous_summary(middle);
    let (instructions, body) = match previous {
        Some(summary) => (
            UPDATE_INSTRUCTIONS,
            format!(
                "{PREVIOUS_SUMMARY_LABEL}\n{summary}\n\n{NEW_MESSAGES_LABEL}\n{}",
                transcript(recent)
            ),
        ),
        None => (FRESH_INSTRUCTIONS, transcript(recent)),
    };
    vec![
        json!({ "role": "system", "content": format!("{instructions} {SUMMARY_TEMPLATE}") }),
        json!({ "role": "user", "content": body }),
    ]
}

fn split_previous_summary(middle: &[Value]) -> (Option<&str>, &[Value]) {
    let previous = middle
        .first()
        .and_then(|message| message["content"].as_str())
        .and_then(|content| content.strip_prefix(SUMMARY_HEADER))
        .filter(|_| middle[0]["role"] == "user")
        .map(str::trim);
    match previous {
        Some(summary) => (Some(summary), &middle[1..]),
        None => (None, middle),
    }
}

fn transcript(middle: &[Value]) -> String {
    let mut text = String::new();
    for line in middle.iter().filter_map(transcript_line) {
        if text.len() + line.len() > TRANSCRIPT_CAP_CHARS {
            break;
        }
        text.push_str(&line);
        text.push('\n');
    }
    text
}

fn transcript_line(message: &Value) -> Option<String> {
    let role = message["role"].as_str().unwrap_or_default();
    let body = message["content"].as_str().unwrap_or_default();
    let calls: Vec<String> = message["tool_calls"]
        .as_array()
        .map(|calls| calls.iter().map(call_line).collect())
        .unwrap_or_default();
    let text = format!("{body} {}", calls.join(", "));
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    let capped: String = text.chars().take(LINE_CAP_CHARS).collect();
    Some(format!("{role}: {capped}"))
}

fn call_line(call: &Value) -> String {
    let function = &call["function"];
    let name = function["name"].as_str().unwrap_or_default();
    let arguments = function["arguments"].as_str().unwrap_or_default();
    format!("{name}({arguments})")
}
