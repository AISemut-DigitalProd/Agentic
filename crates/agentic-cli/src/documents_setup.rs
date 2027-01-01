use std::sync::Arc;

use agentic_core::documents::{DocumentService, HttpImageGenerator, ImageBackend, ScannedAdapters};
use agentic_core::llm::ModelSpec;
use agentic_linux::documents::{PopplerPdfText, PopplerRasterizer, TesseractPageOcr, UnzipArchive};
use tokio::runtime::Handle;

pub(crate) fn document_service(handle: Handle, models: Vec<ModelSpec>) -> DocumentService {
    DocumentService {
        archive: Arc::new(UnzipArchive),
        pdf: Arc::new(PopplerPdfText),
        scanned: Some(ScannedAdapters {
            rasterizer: Arc::new(PopplerRasterizer),
            ocr: Arc::new(TesseractPageOcr),
        }),
        images: Some(ImageBackend {
            generator: Arc::new(HttpImageGenerator::new(reqwest::Client::new(), handle)),
            models,
        }),
    }
}
