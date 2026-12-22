use std::path::Path;

use agentic_core::documents::{OcrBox, PageOcr};

use crate::ocr::{OcrLine, recognize};

pub fn to_ocr_box(line: OcrLine) -> OcrBox {
    OcrBox {
        text: line.text,
        left: i64::from(line.left),
        top: i64::from(line.top),
        right: i64::from(line.right),
        bottom: i64::from(line.bottom),
    }
}

pub struct TesseractPageOcr;

impl PageOcr for TesseractPageOcr {
    fn recognize(&self, image: &Path) -> Result<Vec<OcrBox>, String> {
        Ok(recognize(image)?.into_iter().map(to_ocr_box).collect())
    }
}
