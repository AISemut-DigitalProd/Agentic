use agentic_core::tabs::TabRegistry;

#[test]
fn open_three_close_active_selects_left_neighbor() {
    let mut r = TabRegistry::default();
    let a = r.open("https://a.test", "A");
    let b = r.open("https://b.test", "B");
    let c = r.open("https://c.test", "C");
    assert_eq!(r.active().unwrap().id, c);
    r.close(c);
    assert_eq!(r.active().unwrap().id, b);
    assert!(r.select(a));
    r.close(a);
    assert_eq!(r.active().unwrap().id, b);
    assert_eq!(r.tabs().len(), 1);
}

#[test]
fn closing_last_tab_leaves_no_active() {
    let mut r = TabRegistry::default();
    let a = r.open("https://a.test", "A");
    r.close(a);
    assert!(r.active().is_none());
    assert!(!r.select(a));
}

#[test]
fn session_roundtrip_keeps_order_active_and_next_id() {
    let mut r = TabRegistry::default();
    r.open("https://x.test", "X");
    let y = r.open("https://y.test", "Y");
    let mut back = TabRegistry::from_session(&r.to_session());
    assert_eq!(back.active().unwrap().id, y);
    assert!(back.open("https://z.test", "Z") > y);
}

#[test]
fn closing_inactive_tab_keeps_active() {
    let mut r = TabRegistry::default();
    let a = r.open("https://a.test", "A");
    let b = r.open("https://b.test", "B");
    r.close(a);
    assert_eq!(r.active().unwrap().id, b);
}

#[test]
fn update_changes_url_and_title() {
    let mut r = TabRegistry::default();
    let a = r.open("about:blank", "New Tab");
    r.update(a, Some("https://e.test"), Some("E"));
    assert_eq!(r.active().unwrap().url, "https://e.test");
    assert_eq!(r.active().unwrap().title, "E");
}

#[test]
fn garbage_session_gives_empty_registry() {
    let r = TabRegistry::from_session(&serde_json::json!("nope"));
    assert!(r.tabs().is_empty());
    assert!(r.active().is_none());
}
