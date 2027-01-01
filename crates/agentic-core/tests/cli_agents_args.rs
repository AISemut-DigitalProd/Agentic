#[path = "support/fake_cli.rs"]
mod fake_cli;

use std::time::Duration;

use agentic_core::cli_agents::{
    CLI_AGENTS, IdleHooks, build_args, default_configs, detect_binary, execute_cli, format_prompt,
    run_cli_chat, set_cli_configs, split_simple_args, to_model_spec,
};
use serde_json::{Value, json};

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
fn catalog_matches_slancar() {
    let ids: Vec<&str> = CLI_AGENTS.iter().map(|agent| agent.id).collect();
    assert_eq!(
        ids,
        [
            "claude",
            "antigravity",
            "kilo",
            "hermes",
            "codex",
            "opencode",
            "chatgpt",
            "ollama",
            "grok",
            "cursor",
            "cline",
            "pi",
            "muse",
            "inception",
            "deepseek",
            "openrouter",
            "kimi",
            "devin",
            "copilot",
            "mistral",
            "lmstudio",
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

#[test]
fn all_new_agents_run_through_the_cli_chat_path() {
    let temp = tempfile::tempdir().unwrap();
    let binary = fake_cli::script(temp.path(), "arguments", r#"printf '%s\n' "$@""#);
    let mut configs = default_configs();
    let cases: &[(&str, &str, &[&str])] = &[
        ("chatgpt", "", &[]),
        ("ollama", "qwen2.5:1.5b", &["run", "qwen2.5:1.5b"]),
        ("grok", "", &["-p"]),
        ("cursor", "", &["-p"]),
        ("cline", "", &["--plan", "--auto-approve", "false"]),
        ("pi", "", &["-p"]),
        ("muse", "", &["-p"]),
        ("inception", "--model mercury", &["--model", "mercury"]),
        ("deepseek", "", &[]),
        ("openrouter", "", &[]),
        ("kimi", "", &["-p"]),
        ("devin", "", &["-p"]),
        ("copilot", "", &["-p"]),
        ("mistral", "", &["-p"]),
        (
            "lmstudio",
            "\"example/model id\"",
            &["chat", "example/model id", "-p"],
        ),
    ];
    assert!(configs.iter().all(|config| !config.enabled));
    for (id, extras, _) in cases {
        let config = configs.iter_mut().find(|config| config.id == *id).unwrap();
        config.enabled = true;
        config.command = binary.to_string_lossy().into_owned();
        config.extra_args = (*extras).to_string();
    }
    set_cli_configs(configs.clone());

    let messages: [Value; 1] =
        [json!({ "role": "user", "content": "berikan ringkasan & catatan" })];
    let prompt = format_prompt(&messages);
    for (id, _, args) in cases {
        let agent = CLI_AGENTS.iter().find(|agent| agent.id == *id).unwrap();
        if agent.default_bin.is_none() {
            assert!(detect_binary(id, "").is_none(), "{id}");
        }
        let mut expected = args.to_vec();
        expected.push(&prompt);
        let reply = run_cli_chat(&to_model_spec(agent), &messages, &mut |_| {}).unwrap();
        assert_eq!(reply.content, expected.join("\n"), "{id}");
    }

    let lmstudio = configs
        .iter_mut()
        .find(|config| config.id == "lmstudio")
        .unwrap();
    lmstudio.extra_args.clear();
    set_cli_configs(configs);
    let error = execute_cli(
        "lmstudio",
        PROMPT,
        Duration::from_secs(1),
        &mut IdleHooks {
            on_chunk: &mut |_| {},
            on_wait: &mut |_| {},
        },
    )
    .unwrap_err();
    assert!(error.message.contains("model ID"), "{}", error.message);
}

#[test]
fn ollama_can_use_default_model_with_flags() {
    assert_eq!(
        build_args("ollama", PROMPT, "--verbose"),
        strings(&["run", "llama3.2", "--verbose", PROMPT]),
    );
}
