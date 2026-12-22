mod docx;
mod extractor;
mod image_generation;
mod image_provider;
mod ports;
mod scanned;
mod types;
mod visual_map;
mod xlsx;
mod xml;

pub use extractor::DocumentExtractor;
pub use image_generation::{ImageGenerator, ImageRequest, ImageResponse, generate_image};
pub use image_provider::{IMAGE_TAG, ImageProvider, pick_image_provider};
pub use ports::{ArchiveReader, OcrBox, PageOcr, PdfRasterizer, PdfTextExtractor, ScannedPdfPorts};
pub use scanned::MIN_PDF_TEXT_CHARS;
pub use types::{DocumentContent, DocumentKind, Table, VisualMap};
pub use visual_map::build_visual_map;
