use agentic_core::agent::site_note_message;
use agentic_core::context_files::SiteNotes;
use serde_json::json;
use tempfile::TempDir;

fn notes() -> (TempDir, SiteNotes) {
    let dir = TempDir::new().unwrap();
    let notes = SiteNotes::new(dir.path().join("site-notes"));
    (dir, notes)
}

#[test]
fn save_list_and_delete_round_trip() {
    let (_dir, notes) = notes();
    assert!(notes.list().is_empty());
    let host = notes
        .save("https://www.Example.com/path", "  tombol kirim di kanan  ")
        .unwrap();
    assert_eq!(host, "example.com");
    notes.save("shop.dev", "keranjang").unwrap();
    let listed = notes.list();
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[0].host, "example.com");
    assert_eq!(listed[0].text, "tombol kirim di kanan");
    notes.delete("example.com").unwrap();
    assert_eq!(notes.list().len(), 1);
    notes.delete("example.com").unwrap();
}

#[test]
fn invalid_hosts_are_rejected() {
    let (_dir, notes) = notes();
    assert!(notes.save("../etc/passwd", "x").is_err());
    assert!(notes.save("", "x").is_err());
    assert!(notes.delete("a/b").is_err());
}

#[test]
fn page_snapshot_url_selects_the_note_with_parent_domain_fallback() {
    let (_dir, notes) = notes();
    notes.save("example.com", "catatan induk").unwrap();
    let raw = json!({"url": "https://app.example.com/x"}).to_string();
    let message = site_note_message(&notes, &raw).unwrap();
    assert_eq!(message["role"], "user");
    assert!(
        message["content"]
            .as_str()
            .unwrap()
            .contains("catatan induk")
    );
}

#[test]
fn no_note_or_bad_snapshot_adds_nothing() {
    let (_dir, notes) = notes();
    notes.save("example.com", "catatan").unwrap();
    assert!(site_note_message(&notes, r#"{"url":"https://other.dev"}"#).is_none());
    assert!(site_note_message(&notes, "not json").is_none());
    assert!(site_note_message(&notes, "{}").is_none());
}
