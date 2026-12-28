use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;

use super::builtin_files::text;
use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::context::truncate_head_tail;
use crate::documents::{DocumentService, ImageRequest};
use crate::files::FileTools;
use crate::safety::fence_untrusted_content;
use crate::ui_text;

pub const DOCUMENTS_UNAVAILABLE: &str = "Document tools are not configured.";
const MAX_DOCUMENT_CHARS: usize = 24_000;
const DOCUMENT_LABEL: &str = "document";
const ARTIFACT_PREFIX: &str = "artifacts/";
const IMAGE_DIRECTORY: &str = "images";
const IMAGE_EXTENSION: &str = "png";
const SAVED_HEADER: &str = "Saved images:";

fn continue_with(observation: String) -> ActionOutcome {
    ActionOutcome::Continue { observation }
}

fn image_request(action: &Value) -> ImageRequest {
    let mut request = ImageRequest::new(text(action, "prompt"));
    let size = text(action, "size");
    if !size.is_empty() {
        request.size = Some(size.to_string());
    }
    if let Some(count) = action["count"].as_u64() {
        request.count = u32::try_from(count).unwrap_or(u32::MAX);
    }
    request
}

fn image_file_name(index: usize) -> String {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis())
        .unwrap_or_default();
    format!(
        "{IMAGE_DIRECTORY}/image-{stamp}-{}.{IMAGE_EXTENSION}",
        index + 1
    )
}

fn save_images(files: &FileTools, images: &[Vec<u8>]) -> Result<String, String> {
    let mut lines = vec![SAVED_HEADER.to_string()];
    for (index, bytes) in images.iter().enumerate() {
        let name = image_file_name(index);
        files.save_artifact_bytes(&name, bytes)?;
        lines.push(format!("{ARTIFACT_PREFIX}{name}"));
    }
    Ok(lines.join("\n"))
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn with_documents(mut self, service: DocumentService) -> Self {
        self.documents = Some(service);
        self
    }

    pub(super) fn read_document(&mut self, action: &Value) -> ActionOutcome {
        let Some(service) = self.documents.clone() else {
            return continue_with(DOCUMENTS_UNAVAILABLE.into());
        };
        let raw = text(action, "path");
        self.ui.log(&ui_text::render(
            ui_text::READ_DOCUMENT_LOG,
            &[("path", raw)],
        ));
        continue_with(self.file_output(|files| {
            let path = files.resolve_document(raw)?;
            let content = service.read(&path)?;
            Ok(fence_untrusted_content(
                DOCUMENT_LABEL,
                &truncate_head_tail(&content.text, MAX_DOCUMENT_CHARS),
            ))
        }))
    }

    pub(super) fn generate_image(&mut self, action: &Value) -> ActionOutcome {
        let Some(service) = self.documents.clone() else {
            return continue_with(DOCUMENTS_UNAVAILABLE.into());
        };
        let request = image_request(action);
        self.ui.log(&ui_text::render(
            ui_text::GENERATE_IMAGE_LOG,
            &[("prompt", &request.prompt)],
        ));
        let provider = Some(text(action, "provider")).filter(|label| !label.is_empty());
        continue_with(self.file_output(|files| {
            let response = service.generate(provider, &request)?;
            save_images(files, &response.images)
        }))
    }
}
