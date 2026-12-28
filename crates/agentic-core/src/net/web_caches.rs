use super::extract_cache::{EXTRACT_CACHE_TTL, ExtractCache, extract_cache_dir};
use super::search_cache::SearchCache;
use crate::settings::AppPaths;

pub struct WebCaches {
    pub search: SearchCache,
    pub extract: ExtractCache,
}

impl WebCaches {
    pub fn new(search: SearchCache, extract: ExtractCache) -> Self {
        Self { search, extract }
    }

    pub fn for_paths(paths: &AppPaths) -> Self {
        Self::new(
            SearchCache::default(),
            ExtractCache::new(extract_cache_dir(paths), EXTRACT_CACHE_TTL),
        )
    }
}
