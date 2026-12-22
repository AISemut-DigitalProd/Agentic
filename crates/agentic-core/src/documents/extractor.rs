use std::path::Path;

use super::docx::parse_docx;
use super::ports::{ArchiveReader, PdfTextExtractor, ScannedPdfPorts};
use super::scanned::{has_enough_text, missing_ocr_error, ocr_pdf};
use super::sheet_relations::{
    SheetRef, WORKBOOK, WORKBOOK_RELATIONS, declared_sheet_names, related_sheets,
};
use super::types::{DocumentContent, DocumentKind, Table};
use super::xlsx::{parse_shared_strings, parse_sheet};
use crate::table_text::table_to_text;

const DOCX_BODY: &str = "word/document.xml";
const SHARED_STRINGS: &str = "xl/sharedStrings.xml";
const SHEET_PREFIX: &str = "xl/worksheets/sheet";
const SHEET_SUFFIX: &str = ".xml";
const SHEET_TITLE_PREFIX: &str = "Sheet ";
const SECTION_JOIN: &str = "\n\n";
const UNSUPPORTED_ERROR: &str = "unsupported document type; expected .pdf, .docx or .xlsx";

pub struct DocumentExtractor<'a> {
    pub archive: &'a dyn ArchiveReader,
    pub pdf: &'a dyn PdfTextExtractor,
    pub scanned: Option<ScannedPdfPorts<'a>>,
}

impl DocumentExtractor<'_> {
    pub fn extract(&self, path: &Path) -> Result<DocumentContent, String> {
        let extension = path
            .extension()
            .and_then(|extension| extension.to_str())
            .unwrap_or_default();
        match DocumentKind::from_extension(extension) {
            Some(DocumentKind::Pdf) => self.extract_pdf(path),
            Some(DocumentKind::Docx) => self.extract_docx(path),
            Some(DocumentKind::Xlsx) => self.extract_xlsx(path),
            None => Err(UNSUPPORTED_ERROR.to_string()),
        }
    }

    fn extract_pdf(&self, path: &Path) -> Result<DocumentContent, String> {
        let text = self.pdf.extract_text(path)?;
        let (text, visual_maps) = if has_enough_text(&text) {
            (text, Vec::new())
        } else {
            let ports = self.scanned.as_ref().ok_or_else(missing_ocr_error)?;
            ocr_pdf(path, ports)?
        };
        Ok(content(DocumentKind::Pdf, text, Vec::new(), visual_maps))
    }

    fn extract_docx(&self, path: &Path) -> Result<DocumentContent, String> {
        let body = self.archive.read_entry(path, DOCX_BODY)?;
        let (text, tables) = parse_docx(&body);
        Ok(content(DocumentKind::Docx, text, tables, Vec::new()))
    }

    fn extract_xlsx(&self, path: &Path) -> Result<DocumentContent, String> {
        let names = self.archive.entry_names(path)?;
        let shared = if names.iter().any(|name| name == SHARED_STRINGS) {
            parse_shared_strings(&self.archive.read_entry(path, SHARED_STRINGS)?)
        } else {
            Vec::new()
        };
        let mut tables = Vec::new();
        for sheet in self.sheets(path, &names) {
            let xml = self.archive.read_entry(path, &sheet.entry)?;
            tables.push(parse_sheet(&xml, &sheet.title, &shared));
        }
        let sections: Vec<String> = tables
            .iter()
            .map(|table| format!("{}\n{}", table.title, table_to_text(&table.rows)))
            .collect();
        Ok(content(
            DocumentKind::Xlsx,
            sections.join(SECTION_JOIN),
            tables,
            Vec::new(),
        ))
    }

    fn sheets(&self, path: &Path, names: &[String]) -> Vec<SheetRef> {
        let related = self.related(path, names);
        if !related.is_empty() {
            return related;
        }
        let entries = sheet_entry_names(names);
        let titles = self.sheet_titles(path, names, entries.len());
        entries
            .into_iter()
            .zip(titles)
            .map(|(entry, title)| SheetRef { title, entry })
            .collect()
    }

    fn related(&self, path: &Path, names: &[String]) -> Vec<SheetRef> {
        let has = |wanted: &str| names.iter().any(|name| name == wanted);
        if !has(WORKBOOK) || !has(WORKBOOK_RELATIONS) {
            return Vec::new();
        }
        let (Ok(workbook), Ok(relations)) = (
            self.archive.read_entry(path, WORKBOOK),
            self.archive.read_entry(path, WORKBOOK_RELATIONS),
        ) else {
            return Vec::new();
        };
        related_sheets(&workbook, &relations)
            .into_iter()
            .filter(|sheet| has(&sheet.entry))
            .collect()
    }

    fn sheet_titles(&self, path: &Path, names: &[String], count: usize) -> Vec<String> {
        let declared = if names.iter().any(|name| name == WORKBOOK) {
            self.archive
                .read_entry(path, WORKBOOK)
                .map(|xml| declared_sheet_names(&xml))
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        if declared.len() == count {
            return declared;
        }
        (1..=count)
            .map(|number| format!("{SHEET_TITLE_PREFIX}{number}"))
            .collect()
    }
}

fn content(
    kind: DocumentKind,
    text: String,
    tables: Vec<Table>,
    visual_maps: Vec<super::types::VisualMap>,
) -> DocumentContent {
    DocumentContent {
        kind,
        text,
        tables,
        visual_maps,
    }
}

fn sheet_entry_names(names: &[String]) -> Vec<String> {
    let mut numbered: Vec<(u32, String)> = names
        .iter()
        .filter_map(|name| {
            let number = name
                .strip_prefix(SHEET_PREFIX)?
                .strip_suffix(SHEET_SUFFIX)?
                .parse::<u32>()
                .ok()?;
            Some((number, name.clone()))
        })
        .collect();
    numbered.sort();
    numbered.into_iter().map(|(_, name)| name).collect()
}
