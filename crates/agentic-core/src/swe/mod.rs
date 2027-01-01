mod autonomy;
mod ledger;
mod multi_patch;
mod pr_prep;
mod repo_map;
mod verify_detect;
mod worktree_mgr;

pub use autonomy::{SweBrain, SweBrainFuture, run_autonomous_loop};
pub use ledger::{CycleRecord, SweLedgerStore, SweRunLedger, default_ledger_dir, now_secs};
pub use multi_patch::{
    FileEditOp, MultiPatchFileSummary, MultiPatchResult, apply_multi_patch,
};
pub use pr_prep::{
    PrReadinessReport, SecretFinding, build_pr_markdown, check_gh_status, create_github_pr,
    prepare_pr_report, scan_worktree_hygiene,
};
pub use repo_map::{
    FileSymbols, RefHit, RepoMapReport, build_repo_map, format_repo_map, search_references,
};
pub use verify_detect::{
    VerifyOutcome, VerifyProfile, condense_error_digest, detect_verify_profile,
    extract_error_file_snippets, run_verify_cmd,
};
pub use worktree_mgr::{
    WorktreeDiffBundle, WorktreeFileStat, commit_thread_changes, create_thread_worktree,
    file_visual_diff, git_cmd, inspect_thread_diff, prune_thread_worktree, squash_merge_thread,
};
