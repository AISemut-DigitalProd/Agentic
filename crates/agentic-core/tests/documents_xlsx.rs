mod documents_support;

use std::path::Path;

use agentic_core::documents::{DocumentContent, DocumentExtractor, DocumentKind};
use documents_support::{FakeArchive, FakePdfText};

const SHARED_STRINGS: &str =
    r#"<sst><si><t>Nama</t></si><si><t>Skor</t></si><si><t>Budi</t></si></sst>"#;
const SHEET_ONE: &str = r#"<worksheet><sheetData>
<row r="1"><c r="A1" t="s"><v>0</v></c><c r="B1" t="s"><v>1</v></c></row>
<row r="2"><c r="A2" t="s"><v>2</v></c><c r="B2"><v>90</v></c></row>
<row r="3"><c r="B3"><v>75</v></c></row>
</sheetData></worksheet>"#;
const SHEET_TWO: &str = r#"<worksheet><sheetData>
<row r="1"><c r="A1" t="inlineStr"><is><t>Catatan</t></is></c></row>
</sheetData></worksheet>"#;
const WORKBOOK: &str = r#"<workbook><sheets><sheet name="Nilai" sheetId="1"/><sheet name="Ringkas" sheetId="2"/></sheets></workbook>"#;

fn extract(entries: &[(&str, &str)]) -> DocumentContent {
    let archive = FakeArchive::new(entries);
    let pdf = FakePdfText(String::new());
    let extractor = DocumentExtractor {
        archive: &archive,
        pdf: &pdf,
        scanned: None,
    };
    extractor.extract(Path::new("grades.xlsx")).unwrap()
}

#[test]
fn resolves_shared_strings_and_pads_sparse_rows() {
    let content = extract(&[
        ("xl/sharedStrings.xml", SHARED_STRINGS),
        ("xl/worksheets/sheet1.xml", SHEET_ONE),
    ]);
    assert_eq!(content.kind, DocumentKind::Xlsx);
    let rows = &content.tables[0].rows;
    assert_eq!(rows[0], vec!["Nama", "Skor"]);
    assert_eq!(rows[1], vec!["Budi", "90"]);
    assert_eq!(rows[2], vec!["", "75"]);
}

#[test]
fn names_sheets_from_workbook_and_orders_numerically() {
    let content = extract(&[
        ("xl/sharedStrings.xml", SHARED_STRINGS),
        ("xl/workbook.xml", WORKBOOK),
        ("xl/worksheets/sheet10.xml", SHEET_TWO),
        ("xl/worksheets/sheet2.xml", SHEET_ONE),
    ]);
    assert_eq!(content.tables.len(), 2);
    assert_eq!(content.tables[0].title, "Nilai");
    assert_eq!(content.tables[1].title, "Ringkas");
    assert_eq!(content.tables[1].rows, vec![vec!["Catatan".to_string()]]);
}

#[test]
fn falls_back_to_numbered_titles_without_workbook() {
    let content = extract(&[
        ("xl/sharedStrings.xml", SHARED_STRINGS),
        ("xl/worksheets/sheet1.xml", SHEET_ONE),
    ]);
    assert_eq!(content.tables[0].title, "Sheet 1");
    assert!(content.text.starts_with("Sheet 1\n"));
    assert!(content.text.contains("Budi"));
}

const RELATIONS: &str = r#"<Relationships>
<Relationship Id="rId1" Type="worksheet" Target="worksheets/sheet1.xml"/>
<Relationship Id="rId2" Type="worksheet" Target="/xl/worksheets/sheet2.xml"/>
</Relationships>"#;
const SWAPPED_WORKBOOK: &str = r#"<workbook><sheets><sheet name="Ringkas" sheetId="1" r:id="rId2"/><sheet name="Nilai" sheetId="2" r:id="rId1"/></sheets></workbook>"#;

#[test]
fn resolves_sheet_names_through_workbook_relations_not_order() {
    let content = extract(&[
        ("xl/sharedStrings.xml", SHARED_STRINGS),
        ("xl/workbook.xml", SWAPPED_WORKBOOK),
        ("xl/_rels/workbook.xml.rels", RELATIONS),
        ("xl/worksheets/sheet1.xml", SHEET_ONE),
        ("xl/worksheets/sheet2.xml", SHEET_TWO),
    ]);
    assert_eq!(content.tables.len(), 2);
    assert_eq!(content.tables[0].title, "Ringkas");
    assert_eq!(content.tables[1].title, "Nilai");
    assert!(content.text.starts_with("Ringkas\n"));
}

#[test]
fn skips_relations_that_point_to_missing_sheets() {
    let content = extract(&[
        ("xl/sharedStrings.xml", SHARED_STRINGS),
        ("xl/workbook.xml", SWAPPED_WORKBOOK),
        ("xl/_rels/workbook.xml.rels", RELATIONS),
        ("xl/worksheets/sheet1.xml", SHEET_ONE),
    ]);
    assert_eq!(content.tables.len(), 1);
    assert_eq!(content.tables[0].title, "Nilai");
}
