use std::sync::Arc;

use agentic_core::documents::{DocumentService, HttpImageGenerator, ImageBackend, ScannedAdapters};
use agentic_core::llm::ModelSpec;
use agentic_linux::documents::{PopplerPdfText, PopplerRasterizer, TesseractPageOcr, UnzipArchive};

pub(super) fn document_service(http: &reqwest::Client, models: Vec<ModelSpec>) -> DocumentService {
    let handle = tauri::async_runtime::handle().inner().clone();
    DocumentService {
        archive: Arc::new(UnzipArchive),
        pdf: Arc::new(PopplerPdfText),
        scanned: Some(ScannedAdapters {
            rasterizer: Arc::new(PopplerRasterizer),
            ocr: Arc::new(TesseractPageOcr),
        }),
        images: Some(ImageBackend {
            generator: Arc::new(HttpImageGenerator::new(http.clone(), handle)),
            models,
        }),
    }
}
