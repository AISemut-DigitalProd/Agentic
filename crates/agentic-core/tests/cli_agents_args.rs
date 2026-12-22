use agentic_core::cli_agents::{CLI_AGENTS, build_args, split_simple_args};

const PROMPT: &str = "do work";

fn strings(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|part| part.to_string()).collect()
}

#[test]
fn splits_on_whitespace() {
    assert_eq!(split_simple_args("  --a   --b "), strings(&["--a", "--b"]));
}

#[test]
fn keeps_quoted_segments_together() {
    assert_eq!(
        split_simple_args("--model \"big one\" 'x y'"),
        strings(&["--model", "big one", "x y"])
    );
}

#[test]
fn empty_input_yields_no_args() {
    assert!(split_simple_args("   ").is_empty());
}

#[test]
fn six_agents_are_defined() {
    let ids: Vec<&str> = CLI_AGENTS.iter().map(|agent| agent.id).collect();
    assert_eq!(
        ids,
        [
            "claude",
            "antigravity",
            "kilo",
            "hermes",
            "codex",
            "opencode"
        ]
    );
}

#[test]
fn claude_uses_prompt_flag_and_text_output() {
    assert_eq!(
        build_args("claude", PROMPT, ""),
        strings(&["-p", PROMPT, "--output-format", "text"])
    );
}

#[test]
fn antigravity_puts_extras_first() {
    assert_eq!(
        build_args("antigravity", PROMPT, "--x"),
        strings(&["--x", "-p", PROMPT, "--output-format", "text"])
    );
}

#[test]
fn kilo_runs_subcommand() {
    assert_eq!(build_args("kilo", PROMPT, ""), strings(&["run", PROMPT]));
}

#[test]
fn hermes_uses_chat_query() {
    assert_eq!(
        build_args("hermes", PROMPT, ""),
        strings(&["chat", "-q", PROMPT])
    );
}

#[test]
fn codex_places_extras_before_prompt() {
    assert_eq!(
        build_args("codex", PROMPT, "--model gpt"),
        strings(&[
            "exec",
            "--skip-git-repo-check",
            "--color",
            "never",
            "--ephemeral",
            "--model",
            "gpt",
            PROMPT
        ])
    );
}

#[test]
fn opencode_runs_standalone() {
    assert_eq!(
        build_args("opencode", PROMPT, ""),
        strings(&["run", "--standalone", "--archived", PROMPT])
    );
}
