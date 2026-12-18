use agentic_core::memory::{
    EmbeddingConfig, MemoryStore, PageIndex, index_visited_page, search_visited_pages,
};
use serde_json::json;
use tempfile::TempDir;
use wiremock::matchers::{body_string_contains, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const KOPI_URL: &str = "https://shop.example/kopi";
const TEH_URL: &str = "https://shop.example/teh";
const KOPI_TEXT: &str = "Kopi arabika dari Gayo dengan rasa buah, kopi sangrai medium.";
const TEH_TEXT: &str = "Teh hijau dari Puncak, diseduh dengan air delapan puluh derajat.";

fn index() -> (TempDir, PageIndex) {
    let dir = TempDir::new().unwrap();
    let index = MemoryStore::at(dir.path().to_path_buf()).page_index();
    (dir, index)
}

async fn answer(server: &MockServer, needle: &str, vector: [f32; 2]) {
    Mock::given(method("POST"))
        .and(path("/v1/embeddings"))
        .and(body_string_contains(needle))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"data": [{"embedding": vector}]})),
        )
        .mount(server)
        .await;
}

fn config(server: &MockServer) -> EmbeddingConfig {
    EmbeddingConfig {
        base_url: format!("{}/v1", server.uri()),
        model: "embed-small".into(),
        api_key: None,
    }
}

#[tokio::test]
async fn semantic_search_ranks_pages_by_meaning() {
    let server = MockServer::start().await;
    answer(&server, "Gayo", [1.0, 0.0]).await;
    answer(&server, "Puncak", [0.0, 1.0]).await;
    answer(&server, "minuman daun", [0.1, 0.9]).await;
    let (_dir, index) = index();
    let http = reqwest::Client::new();
    let config = config(&server);
    for (url, title, text) in [(KOPI_URL, "Kopi", KOPI_TEXT), (TEH_URL, "Teh", TEH_TEXT)] {
        assert!(
            index_visited_page(&index, &http, Some(&config), url, title, text)
                .await
                .unwrap()
        );
    }
    assert_eq!(index.page(TEH_URL).unwrap().chunks[0].vector, [0.0, 1.0]);
    let hits = search_visited_pages(&index, &http, Some(&config), "minuman daun", 5).await;
    let urls: Vec<&str> = hits.iter().map(|hit| hit.url.as_str()).collect();
    assert_eq!(urls, [TEH_URL, KOPI_URL]);
    assert!(hits[0].score > hits[1].score);
}

#[tokio::test]
async fn without_embeddings_search_falls_back_to_keywords() {
    let (_dir, index) = index();
    let http = reqwest::Client::new();
    index_visited_page(&index, &http, None, KOPI_URL, "Kopi", KOPI_TEXT)
        .await
        .unwrap();
    index_visited_page(&index, &http, None, TEH_URL, "Teh", TEH_TEXT)
        .await
        .unwrap();
    let hits = search_visited_pages(&index, &http, None, "puncak", 5).await;
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].title, "Teh");
    assert!(
        search_visited_pages(&index, &http, None, "  ", 5)
            .await
            .is_empty()
    );
}

#[tokio::test]
async fn an_unreachable_provider_still_returns_keyword_hits() {
    let server = MockServer::start().await;
    let (_dir, index) = index();
    let http = reqwest::Client::new();
    index.add_page_text(KOPI_URL, "Kopi", KOPI_TEXT).unwrap();
    let hits = search_visited_pages(&index, &http, Some(&config(&server)), "gayo", 5).await;
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].url, KOPI_URL);
}
