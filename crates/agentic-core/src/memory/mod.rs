mod entries;
mod store;
mod target;

pub use store::MemoryStore;
pub use target::{MEMORY_CHAR_BUDGET, MemoryTarget, USER_CHAR_BUDGET};
