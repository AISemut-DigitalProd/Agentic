use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use agentic_core::net::{ExtractCache, is_local_url};
use tempfile::TempDir;

const PUBLIC_URL: &str = "http://8.8.8.8/page";
const PAGE_BODY: &str = "cached page body";
const TTL: Duration = Duration::from_secs(20 * 60);

#[test]
fn extracts_persist_on_disk_across_instances() {
    let dir = TempDir::new().unwrap();
    ExtractCache::new(dir.path().to_path_buf(), TTL).put(PUBLIC_URL, PAGE_BODY);
    let reopened = ExtractCache::new(dir.path().to_path_buf(), TTL);
    assert_eq!(reopened.get(PUBLIC_URL).as_deref(), Some(PAGE_BODY));
}

#[test]
fn expired_extracts_miss() {
    let dir = TempDir::new().unwrap();
    let cache = ExtractCache::new(dir.path().to_path_buf(), Duration::ZERO);
    cache.put(PUBLIC_URL, PAGE_BODY);
    assert!(cache.get(PUBLIC_URL).is_none());
}

#[test]
fn local_and_empty_extracts_are_never_stored() {
    let dir = TempDir::new().unwrap();
    let cache = ExtractCache::new(dir.path().to_path_buf(), TTL);
    for url in [
        "http://localhost/a",
        "http://127.0.0.1/a",
        "http://intranet/a",
    ] {
        assert!(is_local_url(url));
        cache.put(url, PAGE_BODY);
        assert!(cache.get(url).is_none());
    }
    cache.put(PUBLIC_URL, "   ");
    assert!(cache.get(PUBLIC_URL).is_none());
    assert_eq!(
        std::fs::read_dir(dir.path()).map_or(0, |entries| entries.count()),
        0
    );
}

#[test]
fn tampered_entries_for_another_url_miss() {
    let dir = TempDir::new().unwrap();
    let cache = ExtractCache::new(dir.path().to_path_buf(), TTL);
    cache.put(PUBLIC_URL, PAGE_BODY);
    let file = std::fs::read_dir(dir.path())
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let forged = std::fs::read_to_string(&file)
        .unwrap()
        .replace(PUBLIC_URL, "http://8.8.4.4/other");
    std::fs::write(&file, forged).unwrap();
    assert!(cache.get(PUBLIC_URL).is_none());
}

#[tokio::test]
async fn concurrent_extracts_of_one_url_fetch_it_once() {
    let dir = TempDir::new().unwrap();
    let cache = ExtractCache::new(dir.path().to_path_buf(), TTL);
    let fetches = AtomicUsize::new(0);
    let fetch = || async {
        fetches.fetch_add(1, Ordering::SeqCst);
        tokio::task::yield_now().await;
        Ok(PAGE_BODY.to_string())
    };
    let (first, second) = tokio::join!(
        cache.get_or_fetch(PUBLIC_URL, fetch),
        cache.get_or_fetch(PUBLIC_URL, fetch)
    );
    assert_eq!(first.as_deref(), Ok(PAGE_BODY));
    assert_eq!(second.as_deref(), Ok(PAGE_BODY));
    assert_eq!(fetches.load(Ordering::SeqCst), 1);
}
