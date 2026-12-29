use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OcrBox {
    pub text: String,
    pub left: i64,
    pub top: i64,
    pub right: i64,
    pub bottom: i64,
}

pub trait ArchiveReader: Send + Sync {
    fn entry_names(&self, archive: &Path) -> Result<Vec<String>, String>;
    fn read_entry(&self, archive: &Path, name: &str) -> Result<String, String>;
}

pub trait PdfTextExtractor: Send + Sync {
    fn extract_text(&self, pdf: &Path) -> Result<String, String>;
}

pub trait PdfRasterizer: Send + Sync {
    fn render_pages(&self, pdf: &Path) -> Result<Vec<PathBuf>, String>;
    fn release_pages(&self, _pages: &[PathBuf]) {}
}

pub trait PageOcr: Send + Sync {
    fn recognize(&self, image: &Path) -> Result<Vec<OcrBox>, String>;
}

pub struct ScannedPdfPorts<'a> {
    pub rasterizer: &'a dyn PdfRasterizer,
    pub ocr: &'a dyn PageOcr,
}
