use serde_json::{Value, json};

const LINE_CHARS: usize = 120;
const MAX_SUMMARY_LINES: usize = 18;
pub const PINNED_HEAD: usize = 2;
pub const SUMMARY_HEADER: &str = "[Ringkasan progres sebelumnya]";
const SUMMARY_SLACK: usize = 2;
const MIN_SPLIT: usize = 3;
const TOOL_ROLE: &str = "tool";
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
            .and_then(|c| c.strip_prefix(SUMMARY_HEADER))
            .map(|c| vec![c.trim().to_string()])
            .unwrap_or_else(|| user_lines(content, short)),
        _ => Vec::new(),
    }
}

fn user_lines(content: Option<&str>, short: impl Fn(&str) -> String) -> Vec<String> {
    content
        .filter(|c| !SKIPPED_USER_PREFIXES.iter().any(|p| c.starts_with(p)))
        .map(|c| format!("- Hasil/Info: {}", short(c)))
        .into_iter()
        .collect()
}

pub fn history_split(messages: &[Value], keep_tail: usize) -> Option<usize> {
    if messages.len() <= PINNED_HEAD + keep_tail + SUMMARY_SLACK {
        return None;
    }
    let mut split = messages.len().saturating_sub(keep_tail);
    while split > PINNED_HEAD && messages[split]["role"] == TOOL_ROLE {
        split -= 1;
    }
    (split > MIN_SPLIT).then_some(split)
}

pub fn collapse_history(messages: &mut Vec<Value>, split: usize, summary: &str) {
    let tail = messages.split_off(split);
    messages.truncate(PINNED_HEAD);
    messages.push(json!({
        "role": "user",
        "content": format!("{SUMMARY_HEADER}\n{summary}")
    }));
    messages.extend(tail);
}

pub fn compress_history(
    messages: &mut Vec<Value>,
    keep_tail: usize,
    custom_summary: Option<&str>,
) -> bool {
    let Some(split) = history_split(messages, keep_tail) else {
        return false;
    };
    let summary = custom_summary
        .map(str::to_string)
        .unwrap_or_else(|| deterministic_summary(&messages[PINNED_HEAD..split]));
    collapse_history(messages, split, &summary);
    true
}
