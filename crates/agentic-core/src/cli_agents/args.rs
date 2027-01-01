const OUTPUT_FORMAT_FLAGS: [&str; 2] = ["--output-format", "text"];
const OLLAMA_DEFAULT_MODEL: &str = "llama3.2";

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

pub fn build_args(id: &str, prompt: &str, extra_args: &str) -> Vec<String> {
    let extras = split_simple_args(extra_args);
    let fixed: &[&str] = match id {
        "kilo" => &["run"],
        "hermes" => &["chat"],
        "codex" => &[
            "exec",
            "--skip-git-repo-check",
            "--color",
            "never",
            "--ephemeral",
        ],
        "opencode" => &["run", "--standalone", "--archived"],
        "ollama" => &["run"],
        "cline" => &["--plan", "--auto-approve", "false"],
        "lmstudio" => &["chat"],
        _ => &[],
    };
    let mut args: Vec<String> = fixed.iter().map(|part| part.to_string()).collect();
    if id == "ollama" {
        let (model, flags) = match extras.split_first() {
            Some((model, flags)) if !model.starts_with('-') => (model.as_str(), flags),
            _ => (OLLAMA_DEFAULT_MODEL, extras.as_slice()),
        };
        args.push(model.to_string());
        args.extend_from_slice(flags);
    } else {
        args.extend(extras);
    }
    match id {
        "claude" | "antigravity" | "grok" | "cursor" | "pi" | "muse" | "kimi" | "devin"
        | "copilot" | "mistral" | "lmstudio" => args.push("-p".into()),
        "hermes" => args.push("-q".into()),
        _ => {}
    }
    args.push(prompt.to_string());
    if matches!(id, "claude" | "antigravity") {
        args.extend(OUTPUT_FORMAT_FLAGS.map(str::to_string));
    }
    args
}
