mod scan;
mod transfer;

use std::path::PathBuf;

pub use scan::{IMPORT_SOURCES, MAX_IMPORT_BYTES, list_import_candidates};
pub use transfer::{IMPORTED_FROM_KEY, import_skills};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportCandidate {
    pub agent: String,
    pub name: String,
    pub path: PathBuf,
    pub bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportChoice {
    pub agent: String,
    pub name: String,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ImportReport {
    pub imported: Vec<String>,
    pub conflicts: Vec<String>,
    pub failed: Vec<String>,
}
