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
            h: 80
        }
    );
    assert_eq!(
        l.page,
        Rect {
            x: 0,
            y: 80,
            w: 860,
            h: 740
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
        l.tab_strip,
        Rect {
            x: 152,
            y: 0,
            w: 1128,
            h: 80
        }
    );
    assert_eq!(
        l.panel,
        Rect {
            x: 0,
            y: 0,
            w: 1280,
            h: 820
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

const SPLIT_WINDOW_WIDTHS: [u32; 4] = [1280, 1281, 1919, 1];
const SPLIT_WINDOW_HEIGHT: u32 = 820;

#[test]
fn split_widths_sum_to_window_width() {
    for width in SPLIT_WINDOW_WIDTHS {
        let l = compute_layout(width, SPLIT_WINDOW_HEIGHT, 1.0, PanelMode::Split);
        assert_eq!(l.page.w + l.panel.w, width);
        assert_eq!(l.tab_strip.w, l.page.w);
        assert_eq!(l.panel.x, l.page.w);
        assert_eq!(l.panel.h, SPLIT_WINDOW_HEIGHT);
    }
}

#[test]
fn split_gives_panel_the_larger_half_on_odd_widths() {
    let l = compute_layout(1281, SPLIT_WINDOW_HEIGHT, 1.0, PanelMode::Split);
    assert_eq!(l.page.w, 640);
    assert_eq!(l.panel.w, 641);
}
