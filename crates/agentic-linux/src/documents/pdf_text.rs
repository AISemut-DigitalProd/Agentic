use std::path::Path;

use agentic_core::documents::PdfTextExtractor;

use super::command::{POPPLER_MISSING_HINT, path_text, run_capture};

pub const PDFTOTEXT: &str = "pdftotext";
const STDOUT_TARGET: &str = "-";

pub fn pdftotext_args(pdf: &str) -> Vec<&str> {
    vec!["-layout", pdf, STDOUT_TARGET]
}

pub struct PopplerPdfText;

impl PdfTextExtractor for PopplerPdfText {
    fn extract_text(&self, pdf: &Path) -> Result<String, String> {
        let args = pdftotext_args(path_text(pdf)?);
        let bytes = run_capture(PDFTOTEXT, POPPLER_MISSING_HINT, &args)?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }
}
