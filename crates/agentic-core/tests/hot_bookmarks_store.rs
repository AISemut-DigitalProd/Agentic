use std::fs;
use std::os::unix::fs::PermissionsExt;

use agentic_core::ai_tab::{ai_tab_observation, is_ai_host};
use agentic_core::hot_bookmarks::{
    DEFAULT_CATEGORY_ID, HotBookmarkData, HotBookmarks, NO_CATEGORIES, URL_REJECTED,
    normalize_bookmark_url,
};
use tempfile::TempDir;

const PRIVATE_MODE: u32 = 0o600;

#[test]
fn categories_and_items_round_trip() {
    let mut data = HotBookmarkData::default_library();
    let id = data.add_category("Read Later").unwrap();
    assert_eq!(id, "read-later");
    assert_eq!(data.add_category("read later!").unwrap(), "read-later-2");
    assert!(data.add_category("  ").is_none());
    assert!(data.add_item(&id, "example.com", ""));
    assert_eq!(data.categories[1].items[0].title, "example.com");
    assert!(data.add_item("Read Later", "https://example.com", "Example"));
    assert_eq!(data.categories[1].items.len(), 1);
    assert_eq!(data.categories[1].items[0].title, "Example");
    assert!(data.remove_item(&id, "https://example.com/"));
    assert!(data.remove_category(&id));
    assert!(!data.add_item(DEFAULT_CATEGORY_ID, "javascript:alert(1)", ""));
    assert!(data.add_item("missing", "https://rust-lang.org", ""));
    assert_eq!(data.categories[0].items[0].url, "https://rust-lang.org/");
}

#[test]
fn urls_normalize_to_http_or_https_only() {
    assert_eq!(
        normalize_bookmark_url(" example.com/a ").as_deref(),
        Some("https://example.com/a")
    );
    assert_eq!(
        normalize_bookmark_url("http://x.org").as_deref(),
        Some("http://x.org/")
    );
    assert!(normalize_bookmark_url("file:///etc/passwd").is_none());
    assert!(normalize_bookmark_url("").is_none());
}

#[test]
fn store_persists_privately_and_summarizes_categories() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("data/hotbookmarks.json");
    let store = HotBookmarks::at(path.clone());
    assert_eq!(store.load(), HotBookmarkData::default_library());
    assert_eq!(
        store.add("", "https://example.com", "Ex").unwrap(),
        "🔥 Hot Bookmark: saved https://example.com"
    );
    assert_eq!(store.add("", "ftp://x", "").unwrap_err(), URL_REJECTED);
    assert_eq!(
        store.categories_summary(),
        "Hot Bookmark categories:\nFavorites (1): favorites"
    );
    let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, PRIVATE_MODE);
    store.save(&HotBookmarkData::default()).unwrap();
    assert_eq!(store.categories_summary(), NO_CATEGORIES);
    fs::write(&path, "not json").unwrap();
    assert_eq!(store.load(), HotBookmarkData::default_library());
}

#[test]
fn ai_tabs_are_detected_by_host_and_empty_transcripts_ask_to_wait() {
    for host in [
        "gemini.google.com",
        "claude.ai",
        "CHATGPT.com",
        "chat.openai.com",
        "copilot.microsoft.com",
    ] {
        assert!(is_ai_host(host), "{host}");
    }
    assert!(!is_ai_host("example.com"));
    let waiting = ai_tab_observation("claude.ai", "  ").unwrap_err();
    assert_eq!(
        waiting,
        "AI tab claude.ai is still loading or empty. Wait, then retry read_ai_tab."
    );
    let text = ai_tab_observation("claude.ai", "User: hi").unwrap();
    assert!(
        text.starts_with(
            "AI tab transcript from claude.ai:\nUser: hi\n\nExtract the reusable method"
        )
    );
}
