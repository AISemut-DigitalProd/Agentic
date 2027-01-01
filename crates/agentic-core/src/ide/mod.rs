mod diagnostics;
mod diff;
mod fs_ops;
mod projects;
mod workspace_ops;

pub use diagnostics::{
    DiagnosticItem, DiagnosticsReport, build_autofix_prompt, build_fim_prompt,
    build_inline_prompt, run_diagnostics, strip_code_fences,
};
pub use diff::{DiffHunkLine, DiffSummary, compute_line_diff};
pub use fs_ops::{
    IdeFileContent, TreeNode, create_file_exclusive, detect_language, list_tree, read_file_text,
    rename_file_exclusive, safe_resolve, write_file_text,
};
pub use projects::{
    ProjectEntry, ProjectStore, ProjectTemplate, create_project_on_disk,
};
pub use workspace_ops::{
    GitFileStatus, GitStatusSummary, create_folder_exclusive, git_commit_all, git_file_diff,
    git_status_summary, search_in_workspace,
};
