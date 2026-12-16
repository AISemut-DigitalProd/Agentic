use app::window::layout::{PanelMode, Rect, compute_layout};

#[test]
fn side_layout_splits_page_and_panel() {
    let l = compute_layout(1280, 820, 1.0, PanelMode::Side);
    assert_eq!(
        l.tab_strip,
        Rect {
            x: 0,
            y: 0,
            w: 860,
            h: 40
        }
    );
    assert_eq!(
        l.page,
        Rect {
            x: 0,
            y: 40,
            w: 860,
            h: 780
        }
    );
    assert_eq!(
        l.panel,
        Rect {
            x: 860,
            y: 0,
            w: 420,
            h: 820
        }
    );
}

#[test]
fn full_layout_gives_panel_the_page_area() {
    let l = compute_layout(1280, 820, 2.0, PanelMode::Full);
    assert_eq!(
        l.panel,
        Rect {
            x: 0,
            y: 80,
            w: 1280,
            h: 740
        }
    );
    assert_eq!(l.page.w, 0);
}

#[test]
fn tiny_window_never_underflows() {
    let l = compute_layout(300, 30, 1.0, PanelMode::Side);
    assert_eq!(l.page.w, 0);
    assert_eq!(l.page.h, 0);
}
