use agentic_linux::desktop::{EMPTY_SCREEN_TEXT, ScreenArea, ScreenView, screen_report};
use agentic_linux::ocr::{OcrLine, format_lines, parse_tsv, png_size, scale_lines};

const HEADER: &str =
    "level\tpage_num\tblock_num\tpar_num\tline_num\tword_num\tleft\ttop\twidth\theight\tconf\ttext";

fn word(block: u32, line: u32, left: i32, top: i32, width: i32, conf: &str, text: &str) -> String {
    format!("5\t1\t{block}\t1\t{line}\t1\t{left}\t{top}\t{width}\t20\t{conf}\t{text}")
}

fn sample() -> String {
    [
        HEADER.to_string(),
        "4\t1\t1\t1\t1\t0\t10\t10\t200\t20\t-1\t".to_string(),
        word(1, 1, 10, 10, 60, "96.1", "Hello"),
        word(1, 1, 80, 12, 70, "91.0", "World"),
        word(1, 2, 10, 50, 40, "-1", "ghost"),
        word(2, 1, 2000, 300, 100, "88.5", "Submit"),
        word(1, 2, 10, 50, 40, "75.0", " "),
    ]
    .join("\n")
}

#[test]
fn words_group_into_lines_with_boxes_sorted_top_to_bottom() {
    let lines = parse_tsv(&sample());
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].text, "Hello World");
    assert_eq!(
        (lines[0].left, lines[0].top, lines[0].right, lines[0].bottom),
        (10, 10, 150, 32)
    );
    assert_eq!(lines[1].text, "Submit");
}

#[test]
fn far_apart_words_on_one_tesseract_line_become_separate_entries() {
    let tsv = [
        HEADER.to_string(),
        word(1, 1, 300, 140, 60, "90.0", "TAP"),
        word(1, 1, 100, 140, 10, "60.0", "="),
        word(1, 1, 365, 140, 40, "90.0", "now"),
    ]
    .join("\n");
    let lines = parse_tsv(&tsv);
    let texts: Vec<&str> = lines.iter().map(|line| line.text.as_str()).collect();
    assert_eq!(texts, vec!["=", "TAP now"]);
    assert_eq!(lines[1].center(), (352, 150));
}

#[test]
fn lines_format_with_center_coordinates_and_a_char_cap() {
    let lines = parse_tsv(&sample());
    assert_eq!(
        format_lines(&lines, 6000),
        "(80,21) Hello World\n(2050,310) Submit"
    );
    assert_eq!(format_lines(&lines, 5), "(80,2");
}

#[test]
fn png_size_reads_the_ihdr_header_only_for_png_bytes() {
    let mut header = vec![
        0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n', 0, 0, 0, 13,
    ];
    header.extend_from_slice(b"IHDR");
    header.extend_from_slice(&1920u32.to_be_bytes());
    header.extend_from_slice(&1080u32.to_be_bytes());
    assert_eq!(png_size(&header), Some((1920, 1080)));
    assert_eq!(png_size(b"GIF89a not a png at all"), None);
}

#[test]
fn screen_report_keeps_only_the_shared_monitor_in_its_own_coordinates() {
    let view = ScreenView {
        image_size: (3840, 1171),
        area: Some(ScreenArea {
            x: 1920,
            y: 91,
            width: 1920,
            height: 1080,
        }),
        cursor: Some((960.0, 540.0)),
    };
    let report = screen_report(&view, &parse_tsv(&sample()));
    assert!(
        report.starts_with("SCREEN 1920x1080 · frontmost: unknown"),
        "{report}"
    );
    assert!(report.contains("cursor: (960,540)"));
    assert!(report.ends_with("OCR:\n(130,219) Submit"), "{report}");
}

#[test]
fn screen_report_without_a_session_uses_the_image_and_flags_empty_text() {
    let view = ScreenView {
        image_size: (800, 600),
        area: None,
        cursor: None,
    };
    let report = screen_report(&view, &Vec::<OcrLine>::new());
    assert!(report.starts_with("SCREEN 800x600"));
    assert!(report.ends_with(EMPTY_SCREEN_TEXT));
}

#[test]
fn scaling_maps_device_pixels_back_to_css_pixels() {
    let lines = parse_tsv(&sample());
    let scaled = scale_lines(&lines, 1.25);
    assert_eq!(scaled[0].center(), (64, 17));
    assert_eq!(scale_lines(&lines, 0.0), lines);
}
