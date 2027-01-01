use crate::args::{Command, parse};
use crate::exec_cmd::{
    EXIT_BUDGET, EXIT_OK, EXIT_VERIFY_FAILED, exit_code_for_status, parse_exec,
};

#[test]
fn parses_mochi_exec_ci_flags() {
    let args: Vec<String> = [
        "exec",
        "--cwd",
        "/tmp/repo",
        "--worktree",
        "--branch",
        "main",
        "--verify",
        "cargo test",
        "--max-cycles",
        "20",
        "--timeout-mins",
        "90",
        "--model",
        "deepseek-v4.1-flash",
        "--jsonl-events",
        "-o",
        "/tmp/out.txt",
        "--pr-draft",
        "Refactor",
        "auth",
        "module",
    ]
    .iter()
    .map(|s| (*s).to_string())
    .collect();

    let cmd = parse(&args).unwrap();
    let Command::Exec(req) = cmd else { panic!("expected Command::Exec") };
    assert_eq!(req.task, "Refactor auth module");
    assert_eq!(req.cwd.as_deref(), Some("/tmp/repo"));
    assert!(req.worktree);
    assert_eq!(req.base_branch.as_deref(), Some("main"));
    assert_eq!(req.verify_cmd.as_deref(), Some("cargo test"));
    assert_eq!(req.max_cycles, 20);
    assert_eq!(req.timeout_mins, 90);
    assert_eq!(req.model.as_deref(), Some("deepseek-v4.1-flash"));
    assert!(req.json_events);
    assert_eq!(req.output_last_message.as_deref(), Some("/tmp/out.txt"));
    assert!(req.pr_draft);
}

#[test]
fn parses_codex_delegate_and_rejects_empty_task() {
    let ok = parse_exec(&["--delegate".into(), "codex".into(), "fix tests".into()]).unwrap();
    assert!(ok.delegate_codex);
    assert!(parse_exec(&["--worktree".into()]).is_err());
    assert!(parse_exec(&["--delegate".into(), "unknown".into(), "x".into()]).is_err());
    assert_eq!(exit_code_for_status("needs_review"), EXIT_OK);
    assert_eq!(exit_code_for_status("failed"), EXIT_VERIFY_FAILED);
    assert_eq!(exit_code_for_status("stagnated"), EXIT_BUDGET);
}
