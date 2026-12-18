use agentic_core::hot_bookmarks::{
    BookmarkEdit, CATEGORY_NAME_REJECTED, CATEGORY_NOT_FOUND, DEFAULT_CATEGORY_ID, HotBookmarks,
    ITEM_NOT_FOUND, URL_REJECTED,
};
use serde_json::json;
use tempfile::TempDir;

fn store(dir: &TempDir) -> HotBookmarks {
    HotBookmarks::at(dir.path().join("hot_bookmarks.json"))
}

fn edit(op: &str, payload: serde_json::Value) -> BookmarkEdit {
    BookmarkEdit::parse(op, &payload).unwrap()
}

#[test]
fn parses_panel_ops() {
    assert_eq!(edit("hbGet", json!({})), BookmarkEdit::Read);
    assert_eq!(
        edit(
            "hbAddItem",
            json!({"category": "news", "url": "a.test", "title": "A"})
        ),
        BookmarkEdit::AddItem {
            category: "news".into(),
            url: "a.test".into(),
            title: "A".into()
        }
    );
    assert!(BookmarkEdit::parse("memList", &json!({})).is_none());
}

#[test]
fn edits_are_saved_and_returned() {
    let dir = TempDir::new().unwrap();
    let store = store(&dir);
    let (data, outcome) = store.apply(&edit("hbAddCategory", json!({"name": "Read Later"})));
    outcome.unwrap();
    assert_eq!(data.categories[1].id, "read-later");
    let add = json!({"category": "read-later", "url": "https://example.com", "title": "Ex"});
    store.apply(&edit("hbAddItem", add)).1.unwrap();
    let (data, _) = store.apply(&BookmarkEdit::Read);
    assert_eq!(data.categories[1].items[0].url, "https://example.com/");
    let remove = json!({"category": "read-later", "url": "https://example.com/"});
    store.apply(&edit("hbDelItem", remove)).1.unwrap();
    let (data, outcome) = store.apply(&edit("hbDelCategory", json!({"id": "read-later"})));
    outcome.unwrap();
    assert_eq!(data.categories.len(), 1);
    assert_eq!(store.load(), data);
}

#[test]
fn failed_edits_report_reason_and_keep_data() {
    let dir = TempDir::new().unwrap();
    let store = store(&dir);
    let cases = [
        (
            "hbAddCategory",
            json!({"name": "  "}),
            CATEGORY_NAME_REJECTED,
        ),
        (
            "hbDelCategory",
            json!({"id": "missing"}),
            CATEGORY_NOT_FOUND,
        ),
        (
            "hbAddItem",
            json!({"category": DEFAULT_CATEGORY_ID, "url": "ftp://x"}),
            URL_REJECTED,
        ),
        (
            "hbDelItem",
            json!({"category": DEFAULT_CATEGORY_ID, "url": "https://x.test/"}),
            ITEM_NOT_FOUND,
        ),
    ];
    for (op, payload, reason) in cases {
        let (data, outcome) = store.apply(&edit(op, payload));
        assert_eq!(outcome.unwrap_err(), reason);
        assert_eq!(data.categories.len(), 1);
    }
}
