use std::path::PathBuf;

use agentic_linux::documents::{
    POPPLER_MISSING_HINT, UNZIP_MISSING_HINT, list_args, missing_binary_message, order_pages,
    page_number, parse_entry_names, pdftoppm_args, pdftotext_args, read_args, to_ocr_box,
};
use agentic_linux::ocr::OcrLine;

#[test]
fn pdftotext_reads_layout_to_stdout() {
    assert_eq!(
        pdftotext_args("/tmp/a.pdf"),
        vec!["-layout", "/tmp/a.pdf", "-"]
    );
}

#[test]
fn pdftoppm_renders_png_pages_under_the_prefix() {
    let args = pdftoppm_args("/tmp/a.pdf", "/tmp/out/page");
    assert_eq!(
        args,
        vec!["-r", "150", "-png", "/tmp/a.pdf", "/tmp/out/page"]
    );
}

#[test]
fn unzip_args_list_names_and_stream_entries() {
    assert_eq!(list_args("/tmp/a.docx"), vec!["-Z1", "/tmp/a.docx"]);
    assert_eq!(
        read_args("/tmp/a.docx", "word/document.xml"),
        vec!["-p", "/tmp/a.docx", "word/document.xml"]
    );
}

#[test]
fn entry_listing_is_split_into_trimmed_names() {
    let listing = "[Content_Types].xml\r\nword/document.xml\n\n  xl/workbook.xml  \n";
    assert_eq!(
        parse_entry_names(listing),
        vec![
            "[Content_Types].xml",
            "word/document.xml",
            "xl/workbook.xml"
        ]
    );
}

#[test]
fn page_numbers_are_read_from_poppler_file_names() {
    assert_eq!(page_number("page-1.png"), Some(1));
    assert_eq!(page_number("page-12.png"), Some(12));
    assert_eq!(page_number("page-01.png"), Some(1));
    assert_eq!(page_number("notes.txt"), None);
    assert_eq!(page_number("page-x.png"), None);
}

#[test]
fn pages_are_ordered_numerically_and_strangers_dropped() {
    let files = vec![
        PathBuf::from("/w/page-10.png"),
        PathBuf::from("/w/page-2.png"),
        PathBuf::from("/w/readme.txt"),
        PathBuf::from("/w/page-1.png"),
    ];
    assert_eq!(
        order_pages(files),
        vec![
            PathBuf::from("/w/page-1.png"),
            PathBuf::from("/w/page-2.png"),
            PathBuf::from("/w/page-10.png"),
        ]
    );
}

#[test]
fn missing_binary_message_names_binary_and_install_hint() {
    let message = missing_binary_message("pdftotext", POPPLER_MISSING_HINT);
    assert!(message.contains("pdftotext"));
    assert!(message.contains("sudo apt install poppler-utils"));
    assert!(UNZIP_MISSING_HINT.contains("unzip"));
}

#[test]
fn ocr_lines_widen_into_ocr_boxes() {
    let line = OcrLine {
        text: "Invoice".to_string(),
        left: 10,
        top: 20,
        right: 110,
        bottom: 44,
    };
    let boxed = to_ocr_box(line);
    assert_eq!(boxed.text, "Invoice");
    assert_eq!(
        (boxed.left, boxed.top, boxed.right, boxed.bottom),
        (10, 20, 110, 44)
    );
}
