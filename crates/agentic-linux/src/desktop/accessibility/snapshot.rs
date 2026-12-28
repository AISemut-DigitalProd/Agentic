use crate::desktop::ScreenArea;
use crate::ocr::OcrLine;
use crate::vision::Region;

use super::area::into_area;
use super::element::UiElement;
use super::fallback::elements_from_screen;
use super::filter::keep_interactive;
use super::marks::MarkStore;
use super::parse::parse_dump;
use super::port::AccessibilityPort;
use super::render::render_marks;

pub const SOURCE_ATSPI: &str = "at-spi";
pub const SOURCE_SCREEN: &str = "ocr+regions";

pub fn desktop_marks(
    store: &MarkStore,
    port: &dyn AccessibilityPort,
    lines: &[OcrLine],
    regions: &[Region],
) -> String {
    tree_marks(store, port.dump_focused_window(), None)
        .unwrap_or_else(|| screen_marks(store, None, lines, regions))
}

pub fn tree_marks(
    store: &MarkStore,
    dump: Result<String, String>,
    area: Option<ScreenArea>,
) -> Option<String> {
    let tree = into_area(
        dump.map(|text| keep_interactive(parse_dump(&text)))
            .unwrap_or_default(),
        area,
    );
    if tree.is_empty() {
        return None;
    }
    Some(publish(store, SOURCE_ATSPI, tree))
}

pub fn screen_marks(
    store: &MarkStore,
    area: Option<ScreenArea>,
    lines: &[OcrLine],
    regions: &[Region],
) -> String {
    let elements = into_area(elements_from_screen(lines, regions), area);
    publish(store, SOURCE_SCREEN, elements)
}

fn publish(store: &MarkStore, source: &str, elements: Vec<UiElement>) -> String {
    let (snapshot, marks) = store.publish(elements);
    render_marks(snapshot, source, &marks)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakePort(Result<String, String>);

    impl AccessibilityPort for FakePort {
        fn dump_focused_window(&self) -> Result<String, String> {
            self.0.clone()
        }
    }

    fn ocr_line() -> OcrLine {
        OcrLine {
            text: "Buka".to_string(),
            left: 10,
            top: 10,
            right: 50,
            bottom: 30,
        }
    }

    #[test]
    fn tree_elements_are_numbered_and_non_interactive_dropped() {
        let dump = "frame\tWin\t0\t0\t900\t700\t1\npush button\tSimpan\t800\t630\t24\t20\t1";
        let report = desktop_marks(&MarkStore::default(), &FakePort(Ok(dump.into())), &[], &[]);
        assert!(report.contains("via at-spi"));
        assert!(report.contains("1 [button] \"Simpan\" (812,640)"));
        assert!(!report.contains("Win"));
    }

    #[test]
    fn falls_back_to_ocr_when_tree_fails() {
        let port = FakePort(Err("down".to_string()));
        let report = desktop_marks(&MarkStore::default(), &port, &[ocr_line()], &[]);
        assert!(report.contains("via ocr+regions"));
        assert!(report.contains("1 [text] \"Buka\" (30,20)"));
    }

    #[test]
    fn empty_tree_also_falls_back() {
        let port = FakePort(Ok(String::new()));
        let report = desktop_marks(&MarkStore::default(), &port, &[ocr_line()], &[]);
        assert!(report.contains("via ocr+regions"));
    }

    #[test]
    fn new_snapshot_makes_previous_id_stale() {
        let store = MarkStore::default();
        let port = FakePort(Err("down".to_string()));
        desktop_marks(&store, &port, &[ocr_line()], &[]);
        desktop_marks(&store, &port, &[ocr_line()], &[]);
        assert!(store.resolve(1, Some(1)).is_err());
        assert_eq!(store.resolve(1, Some(2)), Ok((30, 20)));
    }

    #[test]
    fn fallback_coordinates_follow_the_shared_monitor_origin() {
        let area = ScreenArea {
            x: 100,
            y: 50,
            width: 800,
            height: 600,
        };
        let shifted = OcrLine {
            left: 110,
            top: 60,
            right: 150,
            bottom: 80,
            ..ocr_line()
        };
        let store = MarkStore::default();
        let report = screen_marks(&store, Some(area), &[shifted, ocr_line()], &[]);
        assert!(report.contains("1 [text] \"Buka\" (30,20)"));
        assert!(!report.contains("2 ["));
    }

    #[test]
    fn tree_coordinates_follow_the_shared_monitor_origin() {
        let area = ScreenArea {
            x: 1000,
            y: 0,
            width: 500,
            height: 500,
        };
        let dump = "push button\tOK\t1100\t100\t20\t20\t1";
        let report = tree_marks(&MarkStore::default(), Ok(dump.into()), Some(area)).unwrap();
        assert!(report.contains("(110,110)"));
    }
}
