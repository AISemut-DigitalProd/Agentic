use serde_json::{Value, json};

const LINE_CHARS: usize = 120;
const MAX_SUMMARY_LINES: usize = 18;
const PINNED_HEAD: usize = 2;
const SUMMARY_SLACK: usize = 2;
const MIN_SPLIT: usize = 3;
const EMPTY_SUMMARY: &str = "Langkah-langkah sebelumnya telah dijalankan.";
const SKIPPED_USER_PREFIXES: [&str; 3] = ["[obs#", "Page context:", "<untrusted_page>"];

pub fn deterministic_summary(middle: &[Value]) -> String {
    let mut lines: Vec<String> = Vec::new();
    for message in middle {
        lines.extend(summary_lines(message));
        if lines.len() >= MAX_SUMMARY_LINES {
            break;
        }
    }
    if lines.is_empty() {
        EMPTY_SUMMARY.to_string()
    } else {
        lines.join("\n")
    }
}

fn summary_lines(message: &Value) -> Vec<String> {
    let content = message["content"].as_str();
    let short = |text: &str| text.chars().take(LINE_CHARS).collect::<String>();
    match message["role"].as_str().unwrap_or_default() {
        "assistant" => match message["tool_calls"].as_array() {
            Some(calls) => calls
                .iter()
                .map(|call| {
                    let name = call["function"]["name"].as_str().unwrap_or("tool");
                    format!("- Tool: {name}")
                })
                .collect(),
            None => content
                .map(|c| format!("- Agent: {}", short(c)))
                .into_iter()
                .collect(),
        },
        "tool" => content
            .map(|c| format!("  -> {}", short(c)))
            .into_iter()
            .collect(),
        "user" => content
            .filter(|c| !SKIPPED_USER_PREFIXES.iter().any(|p| c.starts_with(p)))
            .map(|c| format!("- Hasil/Info: {}", short(c)))
            .into_iter()
            .collect(),
        _ => Vec::new(),
    }
}

pub fn compress_history(
    messages: &mut Vec<Value>,
    keep_tail: usize,
    custom_summary: Option<&str>,
) -> bool {
    if messages.len() <= PINNED_HEAD + keep_tail + SUMMARY_SLACK {
        return false;
    }
    let mut split = messages.len().saturating_sub(keep_tail);
    while split > PINNED_HEAD && messages[split]["role"] == "tool" {
        split -= 1;
    }
    if split <= MIN_SPLIT {
        return false;
    }
    let summary = custom_summary
        .map(str::to_string)
        .unwrap_or_else(|| deterministic_summary(&messages[PINNED_HEAD..split]));
    let tail = messages.split_off(split);
    messages.truncate(PINNED_HEAD);
    messages.push(json!({
        "role": "user",
        "content": format!("[Ringkasan progres sebelumnya]\n{summary}")
    }));
    messages.extend(tail);
    true
}
