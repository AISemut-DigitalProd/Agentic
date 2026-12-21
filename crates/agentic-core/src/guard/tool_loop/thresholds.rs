use crate::tools::{changes_page_state, is_read_only};

pub const EXACT_FAILURE_WARN_AFTER: u32 = 2;
pub const EXACT_FAILURE_BLOCK_AFTER: u32 = 5;
pub const SAME_TOOL_FAILURE_WARN_AFTER: u32 = 3;
pub const SAME_TOOL_FAILURE_HALT_AFTER: u32 = 8;
pub const NO_PROGRESS_WARN_AFTER: u32 = 2;
pub const NO_PROGRESS_BLOCK_AFTER: u32 = 5;

const FAILURE_TOLERANT_TOOLS: [&str; 6] = [
    "run_code",
    "execute_python",
    "execute_rust",
    "navigate",
    "web_extract",
    "eval_js",
];

pub fn is_failure_tolerant(tool: &str) -> bool {
    FAILURE_TOLERANT_TOOLS.contains(&tool)
}

pub fn tracks_no_progress(tool: &str) -> bool {
    is_read_only(tool) || changes_page_state(tool)
}

pub fn resets_progress(tool: &str) -> bool {
    !is_read_only(tool)
}
