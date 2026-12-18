use agentic_core::tabs::{
    GROUP_COLORS, MAX_TOPIC_CHARS, TabRegistry, TopicLabels, clean_topic, decorate_session,
    group_key, groupable_host, tidy, topic_messages,
};

const WIDE: usize = 60;

#[test]
fn tidy_drops_site_suffix_and_counters() {
    assert_eq!(
        tidy("Artikel Panjang Sekali — Contoh Situs Berita", WIDE),
        "Artikel Panjang Sekali"
    );
    assert_eq!(tidy("A - B", WIDE), "A - B");
    assert_eq!(tidy("(12) Halo   Dunia", WIDE), "Halo Dunia");
    assert_eq!(tidy("[3] Berita", WIDE), "Berita");
}

#[test]
fn tidy_truncates_with_ellipsis() {
    let out = tidy(&"x".repeat(80), 20);
    assert_eq!(out.chars().count(), 20);
    assert!(out.ends_with('…'));
}

#[test]
fn group_key_uses_registrable_domain() {
    assert_eq!(group_key("www.example.com"), "example.com");
    assert_eq!(group_key("news.example.co.id"), "example.co.id");
    assert_eq!(group_key("docs.rust-lang.org"), "rust-lang.org");
    assert_eq!(group_key("localhost"), "localhost");
}

#[test]
fn only_remote_web_pages_are_groupable() {
    assert_eq!(
        groupable_host("https://a.example.com/x").as_deref(),
        Some("a.example.com")
    );
    assert!(groupable_host("http://localhost:3000").is_none());
    assert!(groupable_host("http://127.0.0.1/").is_none());
    assert!(groupable_host("about:blank").is_none());
}

#[test]
fn topic_labels_are_cleaned() {
    assert_eq!(
        clean_topic("  \"Programming\" ").as_deref(),
        Some("Programming")
    );
    assert!(clean_topic(" '' ").is_none());
    let long = clean_topic(&"y".repeat(50)).unwrap();
    assert_eq!(long.chars().count(), MAX_TOPIC_CHARS);
    let messages = topic_messages("Rust Book", "doc.rust-lang.org");
    assert_eq!(messages[0]["role"], "system");
    assert!(
        messages[1]["content"]
            .as_str()
            .unwrap()
            .contains("doc.rust-lang.org")
    );
}

#[test]
fn session_tabs_get_tidy_titles_groups_and_colors() {
    let mut registry = TabRegistry::default();
    registry.open(
        "https://www.example.com/a",
        "(2) First Story Here — Example News",
    );
    registry.open("https://news.example.com/b", "Second");
    registry.open("https://rust-lang.org/", "Rust");
    registry.open("about:blank", "New Tab");
    registry.open("https://docs.rs/", "Docs");
    let mut topics = TopicLabels::new();
    topics.insert("https://docs.rs/".into(), "Programming".into());
    let session = decorate_session(registry.to_session(), &topics);
    let tabs = session["tabs"].as_array().unwrap();
    assert_eq!(tabs[0]["tidyTitle"], "First Story Here");
    assert_eq!(tabs[0]["group"], "example.com");
    assert_eq!(tabs[1]["group"], "example.com");
    assert_eq!(tabs[0]["color"], GROUP_COLORS[0]);
    assert_eq!(tabs[1]["color"], GROUP_COLORS[0]);
    assert_eq!(tabs[2]["color"], GROUP_COLORS[1]);
    assert!(tabs[3].get("group").is_none());
    assert_eq!(tabs[4]["group"], "Programming");
    assert_eq!(tabs[4]["color"], GROUP_COLORS[2]);
}

#[test]
fn group_colors_wrap_after_six_groups() {
    let mut registry = TabRegistry::default();
    for index in 0..=GROUP_COLORS.len() {
        registry.open(&format!("https://site{index}.test/"), "Page");
    }
    let session = decorate_session(registry.to_session(), &TopicLabels::new());
    let tabs = session["tabs"].as_array().unwrap();
    assert_eq!(tabs[GROUP_COLORS.len()]["color"], GROUP_COLORS[0]);
}
