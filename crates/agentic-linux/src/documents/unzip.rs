use std::path::Path;

use agentic_core::documents::ArchiveReader;

use super::command::{UNZIP_MISSING_HINT, path_text, run_capture};

pub const UNZIP: &str = "unzip";
const LIST_NAMES_FLAG: &str = "-Z1";
const EXTRACT_TO_STDOUT_FLAG: &str = "-p";

pub fn list_args(archive: &str) -> Vec<&str> {
    vec![LIST_NAMES_FLAG, archive]
}

pub fn read_args<'a>(archive: &'a str, name: &'a str) -> Vec<&'a str> {
    vec![EXTRACT_TO_STDOUT_FLAG, archive, name]
}

pub fn parse_entry_names(listing: &str) -> Vec<String> {
    listing
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect()
}

pub struct UnzipArchive;

impl ArchiveReader for UnzipArchive {
    fn entry_names(&self, archive: &Path) -> Result<Vec<String>, String> {
        let args = list_args(path_text(archive)?);
        let bytes = run_capture(UNZIP, UNZIP_MISSING_HINT, &args)?;
        Ok(parse_entry_names(&String::from_utf8_lossy(&bytes)))
    }

    fn read_entry(&self, archive: &Path, name: &str) -> Result<String, String> {
        let args = read_args(path_text(archive)?, name);
        let bytes = run_capture(UNZIP, UNZIP_MISSING_HINT, &args)?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }
}
