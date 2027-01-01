use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use agentic_core::swe::{
    SweBrain, SweBrainFuture, SweLedgerStore, SweRunLedger, create_thread_worktree,
    extract_error_file_snippets, git_cmd, inspect_thread_diff, prune_thread_worktree,
    run_autonomous_loop,
};
use tempfile::tempdir;

struct HealingMockBrain {
    turn: AtomicUsize,
}

impl SweBrain for HealingMockBrain {
    fn propose_cycle(&self, prompt: String, _prefer_strong: bool) -> SweBrainFuture {
        let step = self.turn.fetch_add(1, Ordering::SeqCst);
        Box::pin(async move {
            if step == 0 {
                Ok(r#"{"summary":"Write initial broken calc","done":false,"ops":[{"op":"write","path":"calc.py","content":"def add(a, b):\n    return a - b\n"}]}"#.into())
            } else {
                assert!(prompt.contains("AssertionError"), "Expected failure digest in prompt: {prompt}");
                Ok(r#"{"summary":"Fix add operator","done":true,"ops":[{"op":"replace","path":"calc.py","find":"return a - b","replace":"return a + b"}]}"#.into())
            }
        })
    }
}

struct RepeatingFailBrain {
    saw_strong: Arc<AtomicBool>,
}

impl SweBrain for RepeatingFailBrain {
    fn propose_cycle(&self, _prompt: String, prefer_strong: bool) -> SweBrainFuture {
        if prefer_strong {
            self.saw_strong.store(true, Ordering::SeqCst);
        }
        Box::pin(async move { Ok(r#"{"summary":"No-op retry","done":false,"ops":[]}"#.into()) })
    }
}

#[tokio::test]
async fn autonomous_loop_self_heals_and_persists_ledger() {
    let dir = tempdir().unwrap();
    let ws = dir.path().join("repo");
    std::fs::create_dir_all(&ws).unwrap();
    std::fs::write(ws.join("calc.py"), "def add(a, b): return 0\n").unwrap();
    std::fs::write(
        ws.join("test_calc.py"),
        "from calc import add\nassert add(2, 3) == 5, 'wrong sum'\n",
    )
    .unwrap();

    let store = SweLedgerStore::new(dir.path().join("ledgers"));
    let mut ledger = SweRunLedger::new(
        "run-heal-1".into(),
        "Fix add".into(),
        "Make add(a, b) return a + b".into(),
        ws.to_string_lossy().into_owned(),
        "python3 test_calc.py".into(),
    );
    ledger.max_cycles = 5;

    let brain = Arc::new(HealingMockBrain { turn: AtomicUsize::new(0) });
    run_autonomous_loop(&mut ledger, &store, brain, Arc::new(AtomicBool::new(false)), |_| {})
        .await
        .unwrap();

    assert_eq!(ledger.status, "needs_review");
    assert_eq!(ledger.current_cycle, 2);
    assert!(!ledger.cycles[0].verify_ok);
    assert!(ledger.cycles[1].verify_ok);

    let reloaded = store.load("run-heal-1").unwrap();
    assert_eq!(reloaded.status, "needs_review");
    assert_eq!(reloaded.cycles.len(), 2);
}

#[tokio::test]
async fn autonomous_loop_detects_stagnation_and_escalates_model() {
    let dir = tempdir().unwrap();
    let ws = dir.path().join("repo");
    std::fs::create_dir_all(&ws).unwrap();
    let store = SweLedgerStore::new(dir.path().join("ledgers"));
    let mut ledger = SweRunLedger::new(
        "run-stag-1".into(),
        "Impossible".into(),
        "Fix failing check".into(),
        ws.to_string_lossy().into_owned(),
        "echo 'AssertionError: constant failure' >&2; exit 1".into(),
    );
    ledger.max_cycles = 10;

    let saw_strong = Arc::new(AtomicBool::new(false));
    let brain = Arc::new(RepeatingFailBrain { saw_strong: Arc::clone(&saw_strong) });
    run_autonomous_loop(&mut ledger, &store, brain, Arc::new(AtomicBool::new(false)), |_| {})
        .await
        .unwrap();

    assert_eq!(ledger.status, "stagnated");
    assert_eq!(ledger.current_cycle, 3);
    assert!(saw_strong.load(Ordering::SeqCst));
}

#[tokio::test]
async fn error_snippet_extraction_and_worktree_autocommit_work() {
    let dir = tempdir().unwrap();
    let repo = dir.path();
    git_cmd(repo, &["init", "-b", "main"]).unwrap();
    git_cmd(repo, &["config", "user.email", "mochi@test.local"]).unwrap();
    git_cmd(repo, &["config", "user.name", "MochiTest"]).unwrap();
    std::fs::write(repo.join("calc.py"), "def add(a, b):\n    return 0\n").unwrap();
    std::fs::write(repo.join("test_calc.py"), "from calc import add\nassert add(2, 3) == 5\n").unwrap();
    git_cmd(repo, &["add", "-A"]).unwrap();
    git_cmd(repo, &["commit", "-m", "init"]).unwrap();

    let snip = extract_error_file_snippets(repo, "File \"test_calc.py\", line 2", 3);
    assert!(snip.contains("assert add(2, 3) == 5"));

    let (root, wt, base, branch) = create_thread_worktree(repo, "auto-c", Some("main")).unwrap();
    let store = SweLedgerStore::new(dir.path().join("ledgers"));
    let mut ledger = SweRunLedger::new(
        "auto-c".into(), "Fix add".into(), "Fix add".into(),
        wt.to_string_lossy().into_owned(), "python3 test_calc.py".into(),
    );
    ledger.branch = branch.clone();
    ledger.base_branch = base.clone();
    let brain = Arc::new(HealingMockBrain { turn: AtomicUsize::new(0) });
    run_autonomous_loop(&mut ledger, &store, brain, Arc::new(AtomicBool::new(false)), |_| {}).await.unwrap();
    assert_eq!(ledger.status, "needs_review");
    let diff = inspect_thread_diff(&wt, &base).unwrap();
    assert_eq!(diff.commits.len(), 1);
    prune_thread_worktree(&root, &wt, &branch).unwrap();
}
