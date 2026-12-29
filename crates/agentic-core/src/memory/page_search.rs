use std::cmp::Ordering;
use std::collections::HashSet;

use super::embeddings::{EmbeddingConfig, cosine, embed};
use super::page_index::{IndexedPage, PageChunk, PageIndex};
use super::visit_history::clip_chars;

pub const PAGE_CHUNK_CHARS: usize = 1200;
pub const PAGE_CHUNK_OVERLAP: usize = 150;
pub const MAX_CHUNKS_PER_PAGE: usize = 16;
pub const PAGE_SNIPPET_CHARS: usize = 240;
const MIN_CHUNK_CHARS: usize = 40;

#[derive(Debug, Clone, PartialEq)]
pub struct PageHit {
    pub url: String,
    pub title: String,
    pub snippet: String,
    pub score: f32,
}

pub fn page_chunks(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let step = PAGE_CHUNK_CHARS - PAGE_CHUNK_OVERLAP;
    (0..chars.len())
        .step_by(step)
        .take_while(|start| *start == 0 || start + PAGE_CHUNK_OVERLAP < chars.len())
        .map(|start| {
            let end = (start + PAGE_CHUNK_CHARS).min(chars.len());
            chars[start..end].iter().collect::<String>()
        })
        .filter(|piece| piece.trim().chars().count() >= MIN_CHUNK_CHARS)
        .take(MAX_CHUNKS_PER_PAGE)
        .collect()
}

pub async fn index_visited_page(
    index: &PageIndex,
    http: &reqwest::Client,
    config: Option<&EmbeddingConfig>,
    url: &str,
    title: &str,
    text: &str,
) -> Result<bool, String> {
    let (page_url, page_title, page_text) = (url.to_string(), title.to_string(), text.to_string());
    let added = on_blocking(index, move |index| {
        index.add_page_text(&page_url, &page_title, &page_text)
    })
    .await??;
    if !added {
        return Ok(false);
    }
    let Some(config) = config else {
        return Ok(true);
    };
    let page_url = url.to_string();
    let stored = on_blocking(index, move |index| {
        index
            .page(&page_url)
            .map(|page| page.text)
            .unwrap_or_default()
    })
    .await?;
    let pieces = page_chunks(&stored);
    let vectors = embed(http, config, &pieces).await?;
    let chunks = pieces
        .into_iter()
        .zip(vectors)
        .map(|(text, vector)| PageChunk { text, vector })
        .collect();
    let page_url = url.to_string();
    on_blocking(index, move |index| {
        index.add_page_vectors(&page_url, chunks)
    })
    .await??;
    Ok(true)
}

async fn on_blocking<R: Send + 'static>(
    index: &PageIndex,
    job: impl FnOnce(PageIndex) -> R + Send + 'static,
) -> Result<R, String> {
    let index = index.clone();
    tokio::task::spawn_blocking(move || job(index))
        .await
        .map_err(|error| error.to_string())
}

pub async fn search_visited_pages(
    index: &PageIndex,
    http: &reqwest::Client,
    config: Option<&EmbeddingConfig>,
    query: &str,
    limit: usize,
) -> Vec<PageHit> {
    let query = query.trim();
    if query.is_empty() || limit == 0 {
        return Vec::new();
    }
    let pages = index.pages();
    if let Some(config) = config
        && let Ok(vectors) = embed(http, config, &[query.to_string()]).await
        && let Some(query_vector) = vectors.first()
    {
        let hits = semantic_hits(&pages, query_vector, limit);
        if !hits.is_empty() {
            return hits;
        }
    }
    keyword_hits(&pages, query, limit)
}

pub fn keyword_hits(pages: &[IndexedPage], query: &str, limit: usize) -> Vec<PageHit> {
    let tokens: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    if tokens.is_empty() {
        return Vec::new();
    }
    let mut scored: Vec<(&IndexedPage, f32)> = pages
        .iter()
        .filter_map(|page| keyword_score(page, &tokens).map(|score| (page, score)))
        .collect();
    scored.sort_by(|a, b| by_score(a.1, b.1).then(b.0.indexed_at.cmp(&a.0.indexed_at)));
    scored
        .into_iter()
        .take(limit)
        .map(|(page, score)| hit(page, &page.text, score))
        .collect()
}

fn semantic_hits(pages: &[IndexedPage], query_vector: &[f32], limit: usize) -> Vec<PageHit> {
    let mut scored: Vec<(&IndexedPage, &PageChunk, f32)> = pages
        .iter()
        .flat_map(|page| page.chunks.iter().map(move |chunk| (page, chunk)))
        .map(|(page, chunk)| (page, chunk, cosine(&chunk.vector, query_vector)))
        .collect();
    scored.sort_by(|a, b| by_score(a.2, b.2));
    let mut seen = HashSet::new();
    scored
        .into_iter()
        .filter(|(page, _, _)| seen.insert(page.url.as_str()))
        .take(limit)
        .map(|(page, chunk, score)| hit(page, &chunk.text, score))
        .collect()
}

fn keyword_score(page: &IndexedPage, tokens: &[String]) -> Option<f32> {
    let haystack = format!("{} {} {}", page.title, page.url, page.text).to_lowercase();
    let counts: Vec<usize> = tokens
        .iter()
        .map(|token| haystack.matches(token.as_str()).count())
        .collect();
    if counts.contains(&0) {
        return None;
    }
    Some(counts.iter().sum::<usize>() as f32)
}

fn by_score(a: f32, b: f32) -> Ordering {
    b.partial_cmp(&a).unwrap_or(Ordering::Equal)
}

fn hit(page: &IndexedPage, text: &str, score: f32) -> PageHit {
    PageHit {
        url: page.url.clone(),
        title: page.title.clone(),
        snippet: clip_chars(text.trim(), PAGE_SNIPPET_CHARS),
        score,
    }
}
