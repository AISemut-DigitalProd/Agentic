use agentic_core::context_files::{SITE_NOTE_HEADER, SiteNotes};

fn notes_with(host: &str, text: &str) -> (tempfile::TempDir, SiteNotes) {
    let dir = tempfile::tempdir().unwrap();
    let notes = SiteNotes::new(dir.path().to_path_buf());
    std::fs::write(notes.note_path(host), text).unwrap();
    (dir, notes)
}

#[test]
fn exact_host_matches() {
    let (_dir, notes) = notes_with("shop.example.com", "click cart");
    let note = notes.lookup("https://shop.example.com/item/1").unwrap();
    assert!(note.starts_with(SITE_NOTE_HEADER));
    assert!(note.ends_with("click cart"));
}

#[test]
fn www_prefix_is_ignored_on_lookup() {
    let (_dir, notes) = notes_with("example.com", "note");
    assert!(notes.lookup("https://www.example.com/").is_some());
}

#[test]
fn www_url_with_port_query_and_mixed_case_matches_bare_host_note() {
    let (_dir, notes) = notes_with("example.com", "note");
    assert!(
        notes
            .lookup("http://WWW.Example.com:8080/a?b=1#c")
            .is_some()
    );
}

#[test]
fn subdomain_falls_back_to_parent_domain_note() {
    let (_dir, notes) = notes_with("example.com", "note");
    assert!(notes.lookup("https://m.shop.example.com/").is_some());
}

#[test]
fn specific_subdomain_note_wins_over_parent() {
    let (_dir, notes) = notes_with("example.com", "parent");
    std::fs::write(notes.note_path("shop.example.com"), "child").unwrap();
    let note = notes.lookup("https://shop.example.com/").unwrap();
    assert!(note.ends_with("child"));
}

#[test]
fn parent_does_not_match_sibling_subdomain_note() {
    let (_dir, notes) = notes_with("shop.example.com", "note");
    assert!(notes.lookup("https://example.com/").is_none());
    assert!(notes.lookup("https://blog.example.com/").is_none());
}

#[test]
fn non_matching_site_gets_nothing() {
    let (_dir, notes) = notes_with("example.com", "note");
    assert!(notes.lookup("https://other.org/").is_none());
    assert!(notes.lookup("https://notexample.com/").is_none());
}

#[test]
fn bare_top_level_domain_note_is_never_matched() {
    let (_dir, notes) = notes_with("com", "note");
    assert!(notes.lookup("https://example.com/").is_none());
}

#[test]
fn non_web_url_gets_nothing() {
    let (_dir, notes) = notes_with("example.com", "note");
    assert!(notes.lookup("file:///etc/passwd").is_none());
}

#[test]
fn blank_note_gives_nothing() {
    let (_dir, notes) = notes_with("example.com", "  ");
    assert!(notes.lookup("https://example.com/").is_none());
}
