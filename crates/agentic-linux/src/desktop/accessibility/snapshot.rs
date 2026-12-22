use crate::ocr::OcrLine;
use crate::vision::Region;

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
    let (source, elements) = collect_elements(port, lines, regions);
    let (snapshot, marks) = store.publish(elements);
    render_marks(snapshot, source, &marks)
}

fn collect_elements(
    port: &dyn AccessibilityPort,
    lines: &[OcrLine],
    regions: &[Region],
) -> (&'static str, Vec<UiElement>) {
    let tree = port
        .dump_focused_window()
        .map(|dump| keep_interactive(parse_dump(&dump)))
        .unwrap_or_default();
    if !tree.is_empty() {
        return (SOURCE_ATSPI, tree);
    }
    (SOURCE_SCREEN, elements_from_screen(lines, regions))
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
}
