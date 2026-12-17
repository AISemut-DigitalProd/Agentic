#[path = "support/fake_cli.rs"]
mod fake_cli;

use std::time::Instant;

use agentic_core::agent::ToolTrace;
use agentic_core::approval::{Risk, consent_spec};
use agentic_core::external::{
    MAX_CAPTURE, OPENCLI_INSTALL_HINT, cap_output, find_opencli_binary, is_read_only_command,
    opencli_args, opencli_observation, parse_and_validate_args, run_opencli_with_bin,
};
use fake_cli::script;
use serde_json::json;
use tempfile::TempDir;

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

#[test]
fn arguments_are_plain_values_without_shell_tokens() {
    assert_eq!(
        opencli_args(&json!({"command": "hn top"})),
        strings(&["hn", "top"])
    );
    assert_eq!(
        opencli_args(&json!({"args": ["list"], "command": "x"})),
        strings(&["list"])
    );
    assert!(
        parse_and_validate_args(&[])
            .unwrap_err()
            .starts_with("opencli needs at least one argument")
    );
    assert!(
        parse_and_validate_args(&strings(&["a"; 17]))
            .unwrap_err()
            .contains("at most 16")
    );
    assert_eq!(
        parse_and_validate_args(&strings(&[" "])).unwrap_err(),
        "argument #1 is empty."
    );
    assert!(
        parse_and_validate_args(&strings(&["ok", "a\nb"]))
            .unwrap_err()
            .starts_with("argument #2 contains control")
    );
    assert!(
        parse_and_validate_args(&strings(&["x; rm -rf"]))
            .unwrap_err()
            .contains("shell token `;`")
    );
    assert_eq!(
        parse_and_validate_args(&strings(&[" hn ", "top"])).unwrap(),
        strings(&["hn", "top"])
    );
}

#[test]
fn read_only_commands_run_freely_and_mutating_ones_need_approval() {
    assert!(is_read_only_command(&strings(&[
        "hn", "top", "--limit", "10"
    ])));
    assert!(!is_read_only_command(&strings(&["twitter", "post", "hi"])));
    assert!(!is_read_only_command(&strings(&[
        "twitter", "search", "delete"
    ])));
    let read = consent_spec("opencli", &json!({"args": ["list"]})).unwrap();
    assert_eq!(
        (read.risk, read.tool.as_str()),
        (Risk::Read, "agent.opencli")
    );
    assert_eq!(
        consent_spec("opencli", &json!({"args": ["x", "post"]}))
            .unwrap()
            .risk,
        Risk::Write
    );
    assert!(consent_spec("opencli", &json!({"args": ["a|b"]})).is_none());
}

#[test]
fn opencli_runs_when_installed_and_explains_when_not() {
    let dir = TempDir::new().unwrap();
    assert!(find_opencli_binary(&[dir.path().to_path_buf()]).is_none());
    let bin = script(dir.path(), "opencli", "echo \"ran $*\"");
    assert_eq!(
        find_opencli_binary(&[dir.path().to_path_buf()]),
        Some(bin.clone())
    );
    assert_eq!(
        run_opencli_with_bin(&bin, &strings(&["hn", "top"]), 5).unwrap(),
        "ran hn top"
    );
    let failing = script(dir.path(), "bad", "echo oops >&2\nexit 3");
    assert_eq!(
        run_opencli_with_bin(&failing, &strings(&["x"]), 5).unwrap_err(),
        "opencli exited with status 3.\noops"
    );
    let quiet = script(dir.path(), "quiet", "exit 0");
    assert_eq!(
        run_opencli_with_bin(&quiet, &strings(&["x"]), 5).unwrap(),
        "opencli finished with no output."
    );
    let missing = dir.path().join("missing");
    assert_eq!(
        run_opencli_with_bin(&missing, &strings(&["x"]), 5).unwrap_err(),
        OPENCLI_INSTALL_HINT
    );
}

#[test]
fn observations_fence_output_and_classify_failures() {
    let now = Instant::now();
    let ok = opencli_observation("hn top", Ok("story".into()), now);
    assert!(ok.text.starts_with("opencli 'hn top':\n<untrusted"));
    assert_eq!(ok.trace, Some(ToolTrace::Succeeded("opencli".into())));
    let missing = opencli_observation("list", Err(OPENCLI_INSTALL_HINT.into()), now);
    assert!(
        missing
            .text
            .starts_with("opencli unavailable: opencli is not installed")
    );
    assert!(missing.failure.is_none());
    let broken = opencli_observation("list", Err("boom".into()), now);
    assert_eq!(broken.text, "opencli 'list' error: boom");
    assert_eq!(broken.failure.unwrap().key, "opencli");
    let capped = cap_output("é".repeat(MAX_CAPTURE));
    assert!(capped.ends_with("\n[output truncated to 64 KiB]"));
}
