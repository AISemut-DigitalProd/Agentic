const OUTPUT_FORMAT_FLAGS: [&str; 2] = ["--output-format", "text"];
const PROMPT_FLAG_AGENTS: [&str; 2] = ["claude", "antigravity"];

pub fn split_simple_args(raw: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    for character in raw.chars() {
        match (quote, character) {
            (Some(open), _) if character == open => quote = None,
            (Some(_), _) => current.push(character),
            (None, '"' | '\'') => quote = Some(character),
            (None, _) if character.is_whitespace() => flush(&mut parts, &mut current),
            (None, _) => current.push(character),
        }
    }
    flush(&mut parts, &mut current);
    parts
}

fn flush(parts: &mut Vec<String>, current: &mut String) {
    if !current.is_empty() {
        parts.push(std::mem::take(current));
    }
}

fn base_args(id: &str, prompt: &str) -> Vec<String> {
    let fixed: &[&str] = match id {
        "kilo" => &["run"],
        "hermes" => &["chat", "-q"],
        "codex" => &[
            "exec",
            "--skip-git-repo-check",
            "--color",
            "never",
            "--ephemeral",
        ],
        "opencode" => &["run", "--standalone", "--archived"],
        _ if PROMPT_FLAG_AGENTS.contains(&id) => &["-p"],
        _ => &[],
    };
    let mut args: Vec<String> = fixed.iter().map(|part| part.to_string()).collect();
    args.push(prompt.to_string());
    if PROMPT_FLAG_AGENTS.contains(&id) {
        args.extend(OUTPUT_FORMAT_FLAGS.iter().map(|part| part.to_string()));
    }
    args
}

pub fn build_args(id: &str, prompt: &str, extra_args: &str) -> Vec<String> {
    let mut args = base_args(id, prompt);
    let insert_at = if PROMPT_FLAG_AGENTS.contains(&id) {
        0
    } else {
        args.len() - 1
    };
    let extras = split_simple_args(extra_args);
    args.splice(insert_at..insert_at, extras);
    args
}
