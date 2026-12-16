mod budget;
mod history;
mod page;
mod visual;

pub use budget::{
    NEAR_TOKEN_LIMIT_CHARS, compress_messages, estimate_messages_chars, near_token_limit,
};
pub use history::{compress_history, deterministic_summary};
pub use page::compact_page_observations;
pub use visual::prune_visual_context;

pub const MAX_SCREENSHOTS: usize = 4;
pub const KEEP_PAGE_CONTEXTS: usize = 1;
pub const COMPRESS_ABOVE_MESSAGES: usize = 14;
pub const KEEP_TAIL_MESSAGES: usize = 10;
