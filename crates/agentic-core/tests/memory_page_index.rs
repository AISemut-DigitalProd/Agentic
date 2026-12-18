use agentic_core::memory::{
    MAX_CHUNKS_PER_PAGE, MAX_PAGE_TEXT_CHARS, MemoryStore, PAGE_CHUNK_CHARS, PAGE_CHUNK_OVERLAP,
    PageChunk, PageIndex, is_indexable_url, keyword_hits, page_chunks,
};
use tempfile::TempDir;

const KOPI_URL: &str = "https://shop.example/kopi";
const TEH_URL: &str = "https://shop.example/teh";
const KOPI_TEXT: &str = "Kopi arabika dari Gayo dengan rasa buah, kopi sangrai medium.";
const TEH_TEXT: &str = "Teh hijau dari Puncak, diseduh dengan air delapan puluh derajat.";

fn index() -> (TempDir, PageIndex) {
    let dir = TempDir::new().unwrap();
    let index = MemoryStore::at(dir.path().to_path_buf()).page_index();
    (dir, index)
}

#[test]
fn page_text_is_stored_and_clipped() {
    let (_dir, index) = index();
    let long = "a".repeat(MAX_PAGE_TEXT_CHARS + 100);
    assert!(index.add_page_text(KOPI_URL, " Kopi ", &long).unwrap());
    let page = index.page(KOPI_URL).unwrap();
    assert_eq!(page.title, "Kopi");
    assert_eq!(page.text.chars().count(), MAX_PAGE_TEXT_CHARS);
    assert!(page.chunks.is_empty());
}

#[test]
fn local_blank_and_short_pages_are_skipped() {
    let (_dir, index) = index();
    assert!(
        !index
            .add_page_text("http://localhost:3000/", "Dev", KOPI_TEXT)
            .unwrap()
    );
    assert!(
        !index
            .add_page_text("about:blank", "Blank", KOPI_TEXT)
            .unwrap()
    );
    assert!(!index.add_page_text(KOPI_URL, "Kopi", "short").unwrap());
    assert!(index.pages().is_empty());
    assert!(!is_indexable_url("http://127.0.0.1:8080/x"));
    assert!(is_indexable_url(KOPI_URL));
}

#[test]
fn vectors_attach_to_an_indexed_page_only() {
    let (_dir, index) = index();
    let chunk = PageChunk {
        text: KOPI_TEXT.into(),
        vector: vec![1.0, 0.0],
    };
    assert!(
        index
            .add_page_vectors(KOPI_URL, vec![chunk.clone()])
            .is_err()
    );
    index.add_page_text(KOPI_URL, "Kopi", KOPI_TEXT).unwrap();
    index
        .add_page_vectors(KOPI_URL, vec![chunk.clone()])
        .unwrap();
    assert_eq!(index.page(KOPI_URL).unwrap().chunks, [chunk]);
}

#[test]
fn keyword_hits_need_every_word_and_rank_by_count() {
    let (_dir, index) = index();
    index.add_page_text(KOPI_URL, "Kopi", KOPI_TEXT).unwrap();
    index.add_page_text(TEH_URL, "Teh", TEH_TEXT).unwrap();
    let pages = index.pages();
    let hits = keyword_hits(&pages, "kopi gayo", 5);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].url, KOPI_URL);
    assert!(hits[0].snippet.starts_with("Kopi arabika"));
    assert!(keyword_hits(&pages, "kopi teh", 5).is_empty());
    assert_eq!(keyword_hits(&pages, "dari", 5).len(), 2);
}

#[test]
fn page_chunks_overlap_and_are_capped() {
    let text = "x".repeat(PAGE_CHUNK_CHARS + PAGE_CHUNK_OVERLAP);
    let chunks = page_chunks(&text);
    assert_eq!(chunks.len(), 2);
    assert_eq!(chunks[1].chars().count(), PAGE_CHUNK_OVERLAP * 2);
    assert!(
        chunks
            .iter()
            .all(|chunk| chunk.chars().count() <= PAGE_CHUNK_CHARS)
    );
    let huge = "y".repeat(PAGE_CHUNK_CHARS * (MAX_CHUNKS_PER_PAGE + 5));
    assert_eq!(page_chunks(&huge).len(), MAX_CHUNKS_PER_PAGE);
    assert!(page_chunks("tiny").is_empty());
}
