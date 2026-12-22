mod documents_support;

use std::path::Path;

use agentic_core::documents::{DocumentExtractor, DocumentKind};
use documents_support::{FakeArchive, FakePdfText};

const DOCUMENT_XML: &str = r#"<?xml version="1.0"?>
<w:document><w:body>
<w:p><w:r><w:t>Laporan &amp; Catatan</w:t></w:r></w:p>
<w:p><w:r><w:t>Baris</w:t></w:r><w:r><w:tab/><w:t>kedua</w:t></w:r></w:p>
<w:tbl>
<w:tr><w:tc><w:p><w:r><w:t>Item</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>Harga</w:t></w:r></w:p></w:tc></w:tr>
<w:tr><w:tc><w:p><w:r><w:t>Kopi</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>15000</w:t></w:r></w:p></w:tc></w:tr>
</w:tbl>
<w:p><w:r><w:t>Penutup</w:t></w:r></w:p>
</w:body></w:document>"#;

fn extract(
    entries: &[(&str, &str)],
    file: &str,
) -> Result<agentic_core::documents::DocumentContent, String> {
    let archive = FakeArchive::new(entries);
    let pdf = FakePdfText(String::new());
    let extractor = DocumentExtractor {
        archive: &archive,
        pdf: &pdf,
        scanned: None,
    };
    extractor.extract(Path::new(file))
}

#[test]
fn extracts_paragraphs_in_order_with_decoded_entities() {
    let content = extract(&[("word/document.xml", DOCUMENT_XML)], "report.docx").unwrap();
    assert_eq!(content.kind, DocumentKind::Docx);
    assert!(
        content
            .text
            .starts_with("Laporan & Catatan\n\nBaris\tkedua")
    );
    assert!(content.text.ends_with("Penutup"));
}

#[test]
fn extracts_tables_as_rows_and_plain_text() {
    let content = extract(&[("word/document.xml", DOCUMENT_XML)], "report.docx").unwrap();
    assert_eq!(content.tables.len(), 1);
    assert_eq!(content.tables[0].title, "Table 1");
    assert_eq!(
        content.tables[0].rows,
        vec![
            vec!["Item".to_string(), "Harga".to_string()],
            vec!["Kopi".to_string(), "15000".to_string()],
        ]
    );
    assert!(content.text.contains("Table 1\n"));
    assert!(content.text.contains("Kopi"));
    assert!(content.text.contains("15000"));
}

#[test]
fn missing_body_entry_is_an_error() {
    assert!(extract(&[], "report.docx").is_err());
}

#[test]
fn unknown_extension_is_rejected() {
    let error = extract(&[], "notes.txt").unwrap_err();
    assert!(error.contains("unsupported"));
}

const NESTED_XML: &str = r#"<w:document><w:body>
<w:tbl>
<w:tr><w:tc><w:p><w:r><w:t>Luar</w:t></w:r></w:p>
<w:tbl><w:tr><w:tc><w:p><w:r><w:t>Dalam</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>Satu</w:t></w:r></w:p></w:tc></w:tr></w:tbl>
</w:tc><w:tc><w:p><w:r><w:t>Sisi</w:t></w:r></w:p></w:tc></w:tr>
</w:tbl>
</w:body></w:document>"#;

#[test]
fn flattens_nested_table_text_into_the_parent_cell() {
    let content = extract(&[("word/document.xml", NESTED_XML)], "nested.docx").unwrap();
    assert_eq!(content.tables.len(), 1);
    assert_eq!(content.tables[0].rows.len(), 1);
    assert_eq!(content.tables[0].rows[0].len(), 2);
    assert!(content.tables[0].rows[0][0].contains("Luar"));
    assert!(content.tables[0].rows[0][0].contains("Dalam"));
    assert!(content.tables[0].rows[0][0].contains("Satu"));
    assert_eq!(content.tables[0].rows[0][1], "Sisi");
}
