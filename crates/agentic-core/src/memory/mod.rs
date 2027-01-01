mod dedupe;
mod embeddings;
mod entries;
mod episodes;
mod frozen;
mod honcho;
mod page_index;
mod page_search;
mod persona;
pub mod profile;
mod retention;
mod state_db;
mod store;
mod target;
mod transcript_index;
mod visit_history;

pub use dedupe::{DUPLICATE_SIMILARITY, EMBEDDINGS_NOT_CONFIGURED, semantic_duplicate};
pub use embeddings::{EMBED_SECRET_KEY, EMBED_TIMEOUT, EmbeddingConfig, cosine, embed};
pub use episodes::EPISODE_LOG_FILE;
pub use frozen::FrozenMemory;
pub use honcho::{HonchoConfig, honcho_query, honcho_store_message, load_honcho_config, save_honcho_config};
pub use persona::{MEMORY_FILE, PersonaDocs, PersonaStore, SOUL_FILE, USER_FILE};
pub use state_db::{FtsHit, StateDb, StateDbStats};
pub use page_index::{
    IndexedPage, MAX_INDEXED_PAGES, MAX_PAGE_TEXT_CHARS, MIN_PAGE_TEXT_CHARS, PageChunk, PageIndex,
    is_indexable_url,
};
pub use page_search::{
    MAX_CHUNKS_PER_PAGE, PAGE_CHUNK_CHARS, PAGE_CHUNK_OVERLAP, PAGE_SNIPPET_CHARS, PageHit,
    index_visited_page, keyword_hits, page_chunks, search_visited_pages,
};
pub use retention::{
    MEMORY_STAMPS_FILE, REPLAY_MAX_BYTES, REPLAY_UNLIMITED_BYTES, RETENTION_DISABLED, purge_replay,
};
pub use store::MemoryStore;
pub use target::{MEMORY_CHAR_BUDGET, MemoryTarget, USER_CHAR_BUDGET};
pub use transcript_index::{index_transcript, transcript_page_url};
pub use visit_history::{
    MAX_VISIT_TITLE_CHARS, MAX_VISIT_URL_CHARS, MAX_VISITS, VISIT_HISTORY_FILE, Visit,
    VisitHistory, is_recordable_url,
};
