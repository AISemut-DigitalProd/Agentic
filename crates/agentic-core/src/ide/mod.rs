mod diagnostics;
mod diff;
mod fs_ops;

pub use diagnostics::{
    DiagnosticItem, DiagnosticsReport, build_autofix_prompt, build_fim_prompt,
    build_inline_prompt, run_diagnostics, strip_code_fences,
};
pub use diff::{DiffHunkLine, DiffSummary, compute_line_diff};
pub use fs_ops::{
    IdeFileContent, TreeNode, detect_language, list_tree, read_file_text, safe_resolve,
    create_file_exclusive, rename_file_exclusive, write_file_text,
};
