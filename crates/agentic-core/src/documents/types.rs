use crate::marks::MarkSnapshot;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentKind {
    Pdf,
    Docx,
    Xlsx,
}

impl DocumentKind {
    pub fn from_extension(extension: &str) -> Option<Self> {
        match extension.to_ascii_lowercase().as_str() {
            "pdf" => Some(Self::Pdf),
            "docx" => Some(Self::Docx),
            "xlsx" => Some(Self::Xlsx),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table {
    pub title: String,
    pub rows: Vec<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisualMap {
    pub page: usize,
    pub snapshot: MarkSnapshot,
    pub rendering: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentContent {
    pub kind: DocumentKind,
    pub text: String,
    pub tables: Vec<Table>,
    pub visual_maps: Vec<VisualMap>,
}
