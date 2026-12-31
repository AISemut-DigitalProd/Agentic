mod budget;
mod dedupe_results;
mod history;
mod image_eviction;
mod page;
mod summary_prompt;
mod tool_results;
mod visual;

pub use budget::{
    CHARS_PER_TOKEN, COMPACT_WINDOW_PERCENT, HISTORY_BUDGET_CHARS, NEAR_TOKEN_LIMIT_CHARS,
    estimate_history_tokens, estimate_messages_chars, exceeds_context_share, history_chars,
    near_token_limit, needs_history_compression,
};
pub use dedupe_results::{IDENTICAL_RESULT_MIN_CHARS, dedupe_identical_results};
pub use history::{
    PINNED_HEAD, SUMMARY_HEADER, collapse_history, compress_history, deterministic_summary,
    history_split,
};
pub use image_eviction::{
    IMAGE_EVICTION_BATCH, ImageCarrier, OUTBOUND_IMAGE_BUDGET_BYTES, OUTBOUND_IMAGE_FLOOR,
    OUTBOUND_IMAGE_LIMIT, retire_count,
};
pub use page::compact_page_observations;
pub use summary_prompt::summary_request;
pub use tool_results::{TOOL_COMPACT_BLOCK, TOOL_RESULT_KEEP_CHARS, compact_tool_results};
pub use visual::prune_visual_context;

pub const KEEP_PAGE_CONTEXTS: usize = 1;
pub const COMPRESS_ABOVE_MESSAGES: usize = 60;
pub const KEEP_TAIL_MESSAGES: usize = 10;
