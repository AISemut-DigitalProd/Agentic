#![allow(dead_code)]

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use agentic_core::documents::{ArchiveReader, OcrBox, PageOcr, PdfRasterizer, PdfTextExtractor};

pub struct FakeArchive {
    pub entries: HashMap<String, String>,
}

impl FakeArchive {
    pub fn new(entries: &[(&str, &str)]) -> Self {
        Self {
            entries: entries
                .iter()
                .map(|(name, body)| (name.to_string(), body.to_string()))
                .collect(),
        }
    }
}

impl ArchiveReader for FakeArchive {
    fn entry_names(&self, _archive: &Path) -> Result<Vec<String>, String> {
        Ok(self.entries.keys().cloned().collect())
    }

    fn read_entry(&self, _archive: &Path, name: &str) -> Result<String, String> {
        self.entries
            .get(name)
            .cloned()
            .ok_or_else(|| format!("missing entry {name}"))
    }
}

pub struct FakePdfText(pub String);

impl PdfTextExtractor for FakePdfText {
    fn extract_text(&self, _pdf: &Path) -> Result<String, String> {
        Ok(self.0.clone())
    }
}

pub struct FakeRasterizer(pub Vec<PathBuf>);

impl PdfRasterizer for FakeRasterizer {
    fn render_pages(&self, _pdf: &Path) -> Result<Vec<PathBuf>, String> {
        Ok(self.0.clone())
    }
}

pub struct FakeOcr(pub Vec<OcrBox>);

impl PageOcr for FakeOcr {
    fn recognize(&self, _image: &Path) -> Result<Vec<OcrBox>, String> {
        Ok(self.0.clone())
    }
}

pub fn ocr_box(text: &str, left: i64, top: i64, right: i64, bottom: i64) -> OcrBox {
    OcrBox {
        text: text.to_string(),
        left,
        top,
        right,
        bottom,
    }
}
