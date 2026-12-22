mod documents_support;

use std::path::{Path, PathBuf};

use agentic_core::documents::{DocumentExtractor, ScannedPdfPorts, build_visual_map};
use documents_support::{FakeArchive, FakeOcr, FakePdfText, FakeRasterizer, ocr_box};

const LAYERED_TEXT: &str = "This PDF carries a real text layer with plenty of words.";

fn page_boxes() -> Vec<agentic_core::documents::OcrBox> {
    vec![
        ocr_box("Total", 100, 200, 160, 220),
        ocr_box("Invoice 42", 100, 100, 220, 130),
    ]
}

#[test]
fn text_layer_is_used_without_ocr() {
    let archive = FakeArchive::new(&[]);
    let pdf = FakePdfText(LAYERED_TEXT.to_string());
    let content = DocumentExtractor {
        archive: &archive,
        pdf: &pdf,
        scanned: None,
    }
    .extract(Path::new("a.pdf"))
    .unwrap();
    assert_eq!(content.text, LAYERED_TEXT);
    assert!(content.visual_maps.is_empty());
}

#[test]
fn scanned_pdf_falls_back_to_ocr_with_visual_map() {
    let archive = FakeArchive::new(&[]);
    let pdf = FakePdfText("  \n".to_string());
    let rasterizer = FakeRasterizer(vec![PathBuf::from("p1.png")]);
    let ocr = FakeOcr(page_boxes());
    let content = DocumentExtractor {
        archive: &archive,
        pdf: &pdf,
        scanned: Some(ScannedPdfPorts {
            rasterizer: &rasterizer,
            ocr: &ocr,
        }),
    }
    .extract(Path::new("scan.pdf"))
    .unwrap();
    assert_eq!(content.text, "Invoice 42\nTotal");
    assert_eq!(content.visual_maps.len(), 1);
    let map = &content.visual_maps[0];
    assert_eq!(map.page, 1);
    assert_eq!(map.snapshot.marks.len(), 2);
    assert_eq!(map.snapshot.marks[0].label, "Invoice 42");
    assert_eq!(
        (map.snapshot.marks[0].x, map.snapshot.marks[0].y),
        (160, 115)
    );
    assert!(map.rendering.contains("1 [text] \"Invoice 42\" (160,115)"));
    assert!(map.rendering.contains("2 [text] \"Total\" (130,210)"));
}

#[test]
fn scanned_pdf_without_ocr_ports_reports_how_to_fix() {
    let archive = FakeArchive::new(&[]);
    let pdf = FakePdfText(String::new());
    let error = DocumentExtractor {
        archive: &archive,
        pdf: &pdf,
        scanned: None,
    }
    .extract(Path::new("scan.pdf"))
    .unwrap_err();
    assert!(error.contains("no OCR"));
}

#[test]
fn ocr_finding_nothing_is_an_error() {
    let archive = FakeArchive::new(&[]);
    let pdf = FakePdfText(String::new());
    let rasterizer = FakeRasterizer(vec![PathBuf::from("p1.png")]);
    let ocr = FakeOcr(Vec::new());
    let result = DocumentExtractor {
        archive: &archive,
        pdf: &pdf,
        scanned: Some(ScannedPdfPorts {
            rasterizer: &rasterizer,
            ocr: &ocr,
        }),
    }
    .extract(Path::new("scan.pdf"));
    assert!(result.is_err());
}

#[test]
fn visual_map_skips_blank_boxes_and_numbers_in_reading_order() {
    let boxes = vec![
        ocr_box("  ", 0, 0, 10, 10),
        ocr_box("B", 50, 10, 70, 30),
        ocr_box("A", 10, 10, 30, 30),
    ];
    let map = build_visual_map(3, &boxes);
    assert_eq!(map.page, 3);
    assert_eq!(map.snapshot.marks.len(), 2);
    assert_eq!(map.snapshot.marks[0].label, "A");
    assert_eq!(map.snapshot.marks[1].number, 2);
}
