use std::fs;
use std::path::{Path, PathBuf};

use agentic_core::documents::PdfRasterizer;

use crate::private_temp::{create_private_dir, remove_file_and_private_parent};

use super::command::{POPPLER_MISSING_HINT, path_text, run_capture};

pub const PDFTOPPM: &str = "pdftoppm";
const RENDER_DPI: &str = "150";
const PAGE_PREFIX: &str = "page";
const PAGE_EXTENSION: &str = "png";
const WORKDIR_PREFIX: &str = "agentic-pdf-";

pub fn pdftoppm_args<'a>(pdf: &'a str, output_prefix: &'a str) -> Vec<&'a str> {
    vec!["-r", RENDER_DPI, "-png", pdf, output_prefix]
}

pub fn page_number(file_name: &str) -> Option<u32> {
    file_name
        .strip_prefix(PAGE_PREFIX)?
        .strip_prefix('-')?
        .strip_suffix(&format!(".{PAGE_EXTENSION}"))?
        .parse()
        .ok()
}

pub fn order_pages(mut files: Vec<PathBuf>) -> Vec<PathBuf> {
    files.retain(|file| page_number_of(file).is_some());
    files.sort_by_key(|file| page_number_of(file));
    files
}

fn page_number_of(file: &Path) -> Option<u32> {
    page_number(file.file_name()?.to_str()?)
}

pub struct PopplerRasterizer;

impl PdfRasterizer for PopplerRasterizer {
    fn render_pages(&self, pdf: &Path) -> Result<Vec<PathBuf>, String> {
        let workdir = create_private_dir(WORKDIR_PREFIX)?;
        render_into(pdf, &workdir).inspect_err(|_| {
            let _ = fs::remove_dir_all(&workdir);
        })
    }

    fn release_pages(&self, pages: &[PathBuf]) {
        for page in pages {
            remove_file_and_private_parent(page, WORKDIR_PREFIX);
        }
    }
}

fn render_into(pdf: &Path, workdir: &Path) -> Result<Vec<PathBuf>, String> {
    let prefix = workdir.join(PAGE_PREFIX);
    let args = pdftoppm_args(path_text(pdf)?, path_text(&prefix)?);
    run_capture(PDFTOPPM, POPPLER_MISSING_HINT, &args)?;
    let files = fs::read_dir(workdir)
        .map_err(|error| error.to_string())?
        .flatten()
        .map(|entry| entry.path())
        .collect();
    Ok(order_pages(files))
}
