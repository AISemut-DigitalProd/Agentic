use std::time::{Duration, Instant};

use agentic_core::agent::{GUARD_TTL, MAX_GUARD_EVENTS, PageGuards, upload_page_allowed};

const PAGE: &str = "https://example.com/upload";
const JUST_BEFORE: Duration = Duration::from_secs(44);

#[test]
fn confirm_expires_after_45_seconds() {
    let now = Instant::now();
    let mut guards = PageGuards::default();
    guards.queue_confirm(true, now);
    assert!(guards.take_confirm(now + JUST_BEFORE));
    assert!(!guards.take_confirm(now), "a confirm answer is used once");
    guards.queue_confirm(true, now);
    assert!(!guards.take_confirm(now + GUARD_TTL));
    guards.queue_confirm(false, now);
    assert!(!guards.take_confirm(now));
}

#[test]
fn upload_requires_same_document_and_existing_file() {
    let now = Instant::now();
    let file = tempfile::NamedTempFile::new().unwrap();
    let path = file.path().to_path_buf();
    let mut guards = PageGuards::default();
    guards.queue_upload(path.clone(), PAGE.into(), now);
    assert_eq!(guards.take_upload("https://evil.example/upload", now), None);
    guards.queue_upload(path.clone(), PAGE.into(), now);
    assert_eq!(
        guards.take_upload(&format!("{PAGE}#form"), now),
        Some(path.clone())
    );
    guards.queue_upload(path.clone(), PAGE.into(), now);
    assert_eq!(guards.take_upload(PAGE, now + GUARD_TTL), None);
    guards.queue_upload(path.with_extension("missing"), PAGE.into(), now);
    assert_eq!(guards.take_upload(PAGE, now), None);
}

#[test]
fn events_are_capped_at_32() {
    let mut guards = PageGuards::default();
    for index in 0..40 {
        guards.record(format!("event {index}"));
    }
    let events = guards.drain();
    assert_eq!(events.len(), MAX_GUARD_EVENTS);
    assert!(guards.drain().is_empty());
}

#[test]
fn only_https_pages_accept_uploads() {
    assert!(upload_page_allowed("https://example.com"));
    assert!(upload_page_allowed("HTTPS://example.com"));
    assert!(!upload_page_allowed("http://example.com"));
    assert!(!upload_page_allowed(
        "tauri://localhost/selftest/dialogs.html"
    ));
    assert!(!upload_page_allowed("file:///etc/passwd"));
}
