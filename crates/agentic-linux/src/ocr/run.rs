use std::path::Path;
use std::process::{Command, Stdio};

use super::tsv::{OcrLine, parse_tsv};

pub const TESSERACT: &str = "tesseract";
#[cfg(target_os = "macos")]
pub const TESSERACT_MISSING: &str =
    "OCR needs tesseract. Ask the user to install it: brew install tesseract";
#[cfg(not(target_os = "macos"))]
pub const TESSERACT_MISSING: &str =
    "OCR needs tesseract. Ask the user to install it: sudo apt install tesseract-ocr";
const LANGUAGE: &str = "eng";

pub fn recognize(image: &Path) -> Result<Vec<OcrLine>, String> {
    let output = Command::new(TESSERACT)
        .arg(image)
        .args(["stdout", "-l", LANGUAGE, "tsv"])
        .stdin(Stdio::null())
        .output()
        .map_err(|_| TESSERACT_MISSING.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    Ok(parse_tsv(&String::from_utf8_lossy(&output.stdout)))
}
