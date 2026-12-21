use serde_json::{Value, json};

const SUMMARY_INSTRUCTIONS: &str = "Summarize the following agent work history into a compact progress note, in the same language as the task. Keep the goal, successful steps, important data (numbers, URLs, names, form inputs), failures with their causes, and every still-relevant [obs#N] ID. Do not add new facts. Write at most 20 points, without an opening paragraph.";
const LINE_CAP_CHARS: usize = 600;
const TRANSCRIPT_CAP_CHARS: usize = 16_000;

pub fn summary_request(middle: &[Value]) -> Vec<Value> {
    vec![
        json!({ "role": "system", "content": SUMMARY_INSTRUCTIONS }),
        json!({ "role": "user", "content": transcript(middle) }),
    ]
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
