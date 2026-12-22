use std::path::Path;
use std::sync::Arc;

use super::extractor::DocumentExtractor;
use super::image_generation::{ImageGenerator, ImageRequest, ImageResponse, generate_image};
use super::ports::{ArchiveReader, PageOcr, PdfRasterizer, PdfTextExtractor, ScannedPdfPorts};
use super::types::DocumentContent;
use crate::llm::ModelSpec;
use crate::settings::AgentSettings;

const NO_IMAGE_BACKEND: &str = "image generation is not available in this build.";

#[derive(Clone)]
pub struct ScannedAdapters {
    pub rasterizer: Arc<dyn PdfRasterizer>,
    pub ocr: Arc<dyn PageOcr>,
}

#[derive(Clone)]
pub struct ImageBackend {
    pub generator: Arc<dyn ImageGenerator>,
    pub models: Vec<ModelSpec>,
}

#[derive(Clone)]
pub struct DocumentService {
    pub archive: Arc<dyn ArchiveReader>,
    pub pdf: Arc<dyn PdfTextExtractor>,
    pub scanned: Option<ScannedAdapters>,
    pub images: Option<ImageBackend>,
}

impl DocumentService {
    pub fn read(&self, path: &Path) -> Result<DocumentContent, String> {
        let extractor = DocumentExtractor {
            archive: self.archive.as_ref(),
            pdf: self.pdf.as_ref(),
            scanned: self.scanned.as_ref().map(|adapters| ScannedPdfPorts {
                rasterizer: adapters.rasterizer.as_ref(),
                ocr: adapters.ocr.as_ref(),
            }),
        };
        extractor.extract(path)
    }

    pub fn generate(
        &self,
        preferred_label: Option<&str>,
        request: &ImageRequest,
    ) -> Result<ImageResponse, String> {
        let backend = self.images.as_ref().ok_or(NO_IMAGE_BACKEND)?;
        let settings = AgentSettings {
            models: backend.models.clone(),
            ..AgentSettings::default()
        };
        generate_image(
            &settings,
            preferred_label,
            backend.generator.as_ref(),
            request,
        )
    }
}
