use agentic_core::swe::{
    SweRunLedger, create_thread_worktree, git_cmd, prepare_pr_report, prune_thread_worktree,
};
use tempfile::tempdir;

#[test]
fn pre_pr_gate_blocks_leaked_secrets_and_passes_clean_diff() {
    let dir = tempdir().unwrap();
    let repo = dir.path();
    git_cmd(repo, &["init", "-b", "main"]).unwrap();
    git_cmd(repo, &["config", "user.email", "mochi@test.local"]).unwrap();
    git_cmd(repo, &["config", "user.name", "MochiTest"]).unwrap();
    std::fs::write(repo.join("lib.rs"), "pub fn ok() -> bool { true }\n").unwrap();
    git_cmd(repo, &["add", "-A"]).unwrap();
    git_cmd(repo, &["commit", "-m", "init"]).unwrap();

    let (root, wt, base, branch) = create_thread_worktree(repo, "pr-check", Some("main")).unwrap();
    std::fs::write(wt.join("leak.txt"), "api_key = \"super_secret_token_value_1234567890\"\n").unwrap();
    std::fs::write(wt.join(".env"), "SECRET=1\n").unwrap();

    let ledger = SweRunLedger::new(
        "pr-check".into(),
        "Add feature".into(),
        "Implement feature safely".into(),
        wt.to_string_lossy().into_owned(),
        "cargo test".into(),
    );
    let bad = prepare_pr_report(&wt, &base, Some(&ledger)).unwrap();
    assert!(!bad.ready);
    assert!(!bad.secrets.is_empty());
    assert!(!bad.forbidden_files.is_empty());

    std::fs::remove_file(wt.join("leak.txt")).unwrap();
    std::fs::remove_file(wt.join(".env")).unwrap();
    std::fs::write(wt.join("lib.rs"), "pub fn ok() -> bool { true }\npub fn two() -> u8 { 2 }\n").unwrap();

    let good = prepare_pr_report(&wt, &base, Some(&ledger)).unwrap();
    assert!(good.ready);
    assert!(good.secrets.is_empty());
    assert!(good.suggested_title.contains("Add feature"));
    assert!(good.suggested_body.contains("lib.rs"));

    prune_thread_worktree(&root, &wt, &branch).unwrap();
}
