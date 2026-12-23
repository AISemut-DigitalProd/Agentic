use agentic_linux::desktop::{
    AccessibilityPort, MarkStore, STALE_MARKS, ScreenArea, desktop_marks, screen_marks, tree_marks,
};
use agentic_linux::ocr::OcrLine;

struct DownPort;

impl AccessibilityPort for DownPort {
    fn dump_focused_window(&self) -> Result<String, String> {
        Err("down".to_string())
    }
}

fn second_monitor() -> ScreenArea {
    ScreenArea {
        x: 1920,
        y: 0,
        width: 1280,
        height: 720,
    }
}

fn line_at(text: &str, left: i32, top: i32) -> OcrLine {
    OcrLine {
        text: text.to_string(),
        left,
        top,
        right: left + 60,
        bottom: top + 20,
    }
}

#[test]
fn fallback_marks_use_coordinates_relative_to_the_shared_monitor() {
    let store = MarkStore::default();
    let lines = [line_at("Simpan", 2000, 100), line_at("Lain", 100, 100)];
    let report = screen_marks(&store, Some(second_monitor()), &lines, &[]);
    assert!(report.contains("1 [text] \"Simpan\" (110,110)"), "{report}");
    assert!(!report.contains("Lain"));
    assert_eq!(store.resolve(1, None), Ok((110, 110)));
}

#[test]
fn tree_marks_are_shifted_the_same_way_and_empty_trees_yield_nothing() {
    let store = MarkStore::default();
    let dump = "push button\tOK\t2000\t100\t20\t20\t1";
    let report = tree_marks(&store, Ok(dump.to_string()), Some(second_monitor())).unwrap();
    assert!(report.contains("via at-spi"));
    assert_eq!(store.resolve(1, None), Ok((90, 110)));
    assert!(tree_marks(&store, Err("down".to_string()), None).is_none());
}

#[test]
fn a_dead_tree_falls_back_to_the_screen() {
    let store = MarkStore::default();
    let report = desktop_marks(&store, &DownPort, &[line_at("Buka", 10, 10)], &[]);
    assert!(report.contains("via ocr+regions"));
}

#[test]
fn any_other_action_invalidates_the_marks() {
    let store = MarkStore::default();
    screen_marks(&store, None, &[line_at("Buka", 10, 10)], &[]);
    assert!(store.resolve(1, Some(1)).is_ok());
    store.invalidate();
    assert_eq!(store.resolve(1, Some(1)), Err(STALE_MARKS.to_string()));
}

#[test]
fn republishing_makes_the_older_snapshot_stale() {
    let store = MarkStore::default();
    screen_marks(&store, None, &[line_at("Buka", 10, 10)], &[]);
    screen_marks(&store, None, &[line_at("Tutup", 10, 10)], &[]);
    assert_eq!(store.resolve(1, Some(1)), Err(STALE_MARKS.to_string()));
    assert!(store.resolve(1, Some(2)).is_ok());
}
