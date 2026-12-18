use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use url::Url;

use super::store::MemoryStore;
use super::visit_history::{
    clip_chars, is_recordable_url, memory_root, now_secs, save_private_json,
};

const PAGES_DIR: &str = "visited-pages";
const PAGE_FILE_EXTENSION: &str = "json";
const LOCAL_HOSTS: [&str; 3] = ["localhost", "127.0.0.1", "[::1]"];
const PAGE_NOT_INDEXED: &str = "page is not in the visited-page index";
pub const MAX_PAGE_TEXT_CHARS: usize = 40_000;
pub const MIN_PAGE_TEXT_CHARS: usize = 40;
pub const MAX_INDEXED_PAGES: usize = 500;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PageChunk {
    pub text: String,
    pub vector: Vec<f32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IndexedPage {
    pub url: String,
    pub title: String,
    pub text: String,
    pub indexed_at: u64,
    #[serde(default)]
    pub chunks: Vec<PageChunk>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageIndex {
    dir: PathBuf,
}

impl PageIndex {
    pub fn in_dir(dir: &Path) -> Self {
        Self {
            dir: dir.join(PAGES_DIR),
        }
    }

    pub fn add_page_text(&self, url: &str, title: &str, text: &str) -> Result<bool, String> {
        let text = clip_chars(text.trim(), MAX_PAGE_TEXT_CHARS);
        if !is_indexable_url(url) || text.chars().count() < MIN_PAGE_TEXT_CHARS {
            return Ok(false);
        }
        let page = IndexedPage {
            url: url.to_string(),
            title: title.trim().to_string(),
            text,
            indexed_at: now_secs(),
            chunks: Vec::new(),
        };
        self.save(&page)?;
        self.prune();
        Ok(true)
    }

    pub fn add_page_vectors(&self, url: &str, chunks: Vec<PageChunk>) -> Result<(), String> {
        let mut page = self.page(url).ok_or(PAGE_NOT_INDEXED)?;
        page.chunks = chunks;
        self.save(&page)
    }

    pub fn page(&self, url: &str) -> Option<IndexedPage> {
        read_page(&self.file_for(url))
    }

    pub fn pages(&self) -> Vec<IndexedPage> {
        self.page_files()
            .into_iter()
            .filter_map(|(path, _)| read_page(&path))
            .collect()
    }

    fn save(&self, page: &IndexedPage) -> Result<(), String> {
        save_private_json(&self.file_for(&page.url), page)
    }

    fn prune(&self) {
        let mut files = self.page_files();
        let excess = files.len().saturating_sub(MAX_INDEXED_PAGES);
        files.sort_by_key(|(_, modified)| *modified);
        for (path, _) in files.into_iter().take(excess) {
            fs::remove_file(path).ok();
        }
    }

    fn page_files(&self) -> Vec<(PathBuf, SystemTime)> {
        let Ok(entries) = fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                path.extension()
                    .is_some_and(|ext| ext == PAGE_FILE_EXTENSION)
            })
            .filter_map(|path| {
                let modified = fs::metadata(&path).and_then(|meta| meta.modified()).ok()?;
                Some((path, modified))
            })
            .collect()
    }

    fn file_for(&self, url: &str) -> PathBuf {
        let name = URL_SAFE_NO_PAD.encode(Sha256::digest(url.as_bytes()));
        self.dir.join(format!("{name}.{PAGE_FILE_EXTENSION}"))
    }
}

impl MemoryStore {
    pub fn page_index(&self) -> PageIndex {
        PageIndex::in_dir(&memory_root(self))
    }
}

pub fn is_indexable_url(url: &str) -> bool {
    is_recordable_url(url)
        && Url::parse(url)
            .ok()
            .and_then(|parsed| parsed.host_str().map(str::to_string))
            .is_some_and(|host| !LOCAL_HOSTS.contains(&host.as_str()))
}

fn read_page(path: &Path) -> Option<IndexedPage> {
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}
