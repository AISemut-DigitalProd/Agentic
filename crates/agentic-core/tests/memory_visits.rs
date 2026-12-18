use agentic_core::memory::{
    MAX_VISIT_TITLE_CHARS, MAX_VISITS, MemoryStore, VISIT_HISTORY_FILE, Visit, VisitHistory,
    is_recordable_url,
};
use tempfile::TempDir;

const SHOP_URL: &str = "https://shop.example/kopi";
const NEWS_URL: &str = "https://news.example/today";

fn history() -> (TempDir, VisitHistory) {
    let dir = TempDir::new().unwrap();
    let history = MemoryStore::at(dir.path().to_path_buf()).visit_history();
    (dir, history)
}

#[test]
fn visits_are_listed_newest_first_with_a_filter() {
    let (_dir, history) = history();
    history.record_at(SHOP_URL, "Toko Kopi", 10).unwrap();
    history.record_at(NEWS_URL, "Berita", 20).unwrap();
    let all: Vec<String> = history
        .since(0, "", 10)
        .into_iter()
        .map(|visit| visit.url)
        .collect();
    assert_eq!(all, [NEWS_URL, SHOP_URL]);
    let filtered = history.since(0, "KOPI", 10);
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].title, "Toko Kopi");
    assert!(
        history
            .since(15, "", 10)
            .iter()
            .all(|visit| visit.url == NEWS_URL)
    );
}

#[test]
fn non_web_pages_are_not_recorded() {
    let (_dir, history) = history();
    history.record("about:blank", "Blank").unwrap();
    history
        .record("file:///home/user/secret.txt", "Secret")
        .unwrap();
    assert!(history.since(0, "", 10).is_empty());
    assert!(!is_recordable_url("data:text/html,hi"));
    assert!(is_recordable_url(SHOP_URL));
}

#[test]
fn reloading_the_same_page_updates_instead_of_duplicating() {
    let (_dir, history) = history();
    history.record_at(SHOP_URL, "", 10).unwrap();
    history.record_at(SHOP_URL, "Toko Kopi", 11).unwrap();
    history.record_at(SHOP_URL, "", 12).unwrap();
    let visits = history.since(0, "", 10);
    assert_eq!(visits.len(), 1);
    assert_eq!(visits[0].title, "Toko Kopi");
}

#[test]
fn retitle_updates_the_latest_visit_and_clips_the_title() {
    let (_dir, history) = history();
    history.record_at(SHOP_URL, "Old", 10).unwrap();
    history.record_at(NEWS_URL, "Berita", 11).unwrap();
    history
        .retitle(SHOP_URL, &"k".repeat(MAX_VISIT_TITLE_CHARS + 50))
        .unwrap();
    history.retitle("https://unknown.example/", "Nope").unwrap();
    let shop = history.since(0, "shop", 10);
    assert_eq!(shop[0].title.chars().count(), MAX_VISIT_TITLE_CHARS);
    assert_eq!(history.since(0, "", 10).len(), 2);
}

#[test]
fn history_keeps_only_the_newest_visits() {
    let (dir, history) = history();
    let seeded: Vec<Visit> = (0..MAX_VISITS + 2)
        .map(|step| Visit {
            url: format!("https://site.example/{step}"),
            title: String::new(),
            visited_at: step as u64,
        })
        .collect();
    let file = dir.path().join(VISIT_HISTORY_FILE);
    std::fs::write(file, serde_json::to_string(&seeded).unwrap()).unwrap();
    history.record(NEWS_URL, "Berita").unwrap();
    let visits = history.since(0, "", MAX_VISITS + 10);
    assert_eq!(visits.len(), MAX_VISITS);
    assert_eq!(visits[0].url, NEWS_URL);
    assert_eq!(visits.last().unwrap().url, "https://site.example/3");
}
