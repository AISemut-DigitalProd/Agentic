mod dedupe;
mod embeddings;
mod entries;
mod store;
mod target;

pub use dedupe::{DUPLICATE_SIMILARITY, EMBEDDINGS_NOT_CONFIGURED, semantic_duplicate};
pub use embeddings::{EMBED_SECRET_KEY, EMBED_TIMEOUT, EmbeddingConfig, cosine, embed};
pub use store::MemoryStore;
pub use target::{MEMORY_CHAR_BUDGET, MemoryTarget, USER_CHAR_BUDGET};
