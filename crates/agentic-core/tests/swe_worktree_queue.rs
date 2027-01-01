use agentic_core::swe::{
    commit_thread_changes, create_thread_worktree, file_visual_diff, git_cmd, inspect_thread_diff,
    prune_thread_worktree, squash_merge_thread,
};
use tempfile::tempdir;

#[test]
fn parallel_worktrees_diff_squash_merge_and_prune_work() {
    let dir = tempdir().unwrap();
    let repo = dir.path();
    git_cmd(repo, &["init", "-b", "main"]).unwrap();
    git_cmd(repo, &["config", "user.email", "mochi@test.local"]).unwrap();
    git_cmd(repo, &["config", "user.name", "MochiTest"]).unwrap();
    std::fs::write(repo.join("app.txt"), "v1\n").unwrap();
    git_cmd(repo, &["add", "-A"]).unwrap();
    git_cmd(repo, &["commit", "-m", "initial"]).unwrap();

    let (root_a, wt_a, base_a, br_a) = create_thread_worktree(repo, "feat-a", Some("main")).unwrap();
    let (root_b, wt_b, _base_b, br_b) = create_thread_worktree(repo, "feat-b", Some("main")).unwrap();
    assert_eq!(base_a, "main");
    assert_ne!(wt_a, wt_b);

    std::fs::write(wt_a.join("app.txt"), "v1\nfeature-a\n").unwrap();
    std::fs::write(wt_a.join("new_a.txt"), "hello\n").unwrap();
    std::fs::write(wt_b.join("only_b.txt"), "isolated\n").unwrap();

    assert_eq!(std::fs::read_to_string(repo.join("app.txt")).unwrap(), "v1\n");

    let bundle = inspect_thread_diff(&wt_a, "main").unwrap();
    assert_eq!(bundle.files.len(), 2);
    assert!(bundle.total_added >= 2);

    let vdiff = file_visual_diff(&wt_a, "main", "app.txt").unwrap();
    assert_eq!(vdiff.added, 1);

    commit_thread_changes(&wt_a, "feat: add feature a").unwrap();
    let after_commit = inspect_thread_diff(&wt_a, "main").unwrap();
    assert_eq!(after_commit.commits.len(), 1);

    squash_merge_thread(&root_a, "main", &br_a, "feat: squash merge a").unwrap();
    assert!(std::fs::read_to_string(repo.join("app.txt")).unwrap().contains("feature-a"));
    assert!(repo.join("new_a.txt").exists());
    assert!(!repo.join("only_b.txt").exists());

    prune_thread_worktree(&root_a, &wt_a, &br_a).unwrap();
    prune_thread_worktree(&root_b, &wt_b, &br_b).unwrap();
    assert!(!wt_a.exists());
    assert!(!wt_b.exists());
}
