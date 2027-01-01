mod diagnostics;
mod diff;
mod fs_ops;
mod projects;
mod workspace_ops;

pub use diagnostics::{
    DiagnosticItem, DiagnosticsReport, build_autofix_prompt, build_fim_prompt,
    build_inline_prompt, run_diagnostics, run_workspace_syntax_check, strip_code_fences,
};
pub use diff::{DiffHunkLine, DiffSummary, compute_line_diff};
pub use fs_ops::{
    IdeFileContent, TreeNode, create_file_exclusive, detect_language, list_tree, read_file_text,
    rename_file_exclusive, safe_resolve, write_file_text,
};
pub use projects::{
    ProjectEntry, ProjectStore, ProjectTemplate, create_project_on_disk, safe_delete_project_dir,
};
pub use workspace_ops::{
    GitCommitNode, GitFileStatus, GitStatusSummary, create_folder_exclusive, git_commit_all,
    git_diff_summary_for_ai, git_discard_file, git_fetch, git_file_diff, git_file_diff_mode,
    git_init_repo, git_pull, git_push, git_stage_all, git_stage_file, git_status_summary,
    git_unstage_all, git_unstage_file, search_in_workspace,
};
