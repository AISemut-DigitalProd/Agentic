use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;

use super::builtin_files::{ERROR_PREFIX, FILES_UNAVAILABLE, text};
use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::context::truncate_head_tail;
use crate::documents::{DocumentService, ImageRequest, image_format};
use crate::files::FileTools;
use crate::safety::fence_untrusted_content;
use crate::ui_text;

pub const DOCUMENTS_UNAVAILABLE: &str = "Document tools are not configured.";
const MAX_DOCUMENT_CHARS: usize = 24_000;
const DOCUMENT_LABEL: &str = "document";
const ARTIFACT_PREFIX: &str = "artifacts/";
const IMAGE_DIRECTORY: &str = "images";
const SAVED_HEADER: &str = "Saved images:";
const IMAGE_SHOWN_NOTE: &str = "The image is now shown to the user as an output card in chat. You have not seen it: inspect_visual captures the browser, not this image. In the final answer say what was requested (subject, action, setting, style and the prompt used) as the request, never as a confirmed description of the picture, say that the image model can miss details such as the action, and offer to generate another version or draw it as SVG if it does not match.";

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

fn image_file_name(index: usize, bytes: &[u8]) -> String {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis())
        .unwrap_or_default();
    format!(
        "{IMAGE_DIRECTORY}/image-{stamp}-{}.{}",
        index + 1,
        image_format(bytes).extension
    )
}

fn save_images(files: &FileTools, images: &[Vec<u8>]) -> Result<String, String> {
    let mut lines = vec![SAVED_HEADER.to_string()];
    for (index, bytes) in images.iter().enumerate() {
        let name = image_file_name(index, bytes);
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
        let Some(files) = self.files.as_ref() else {
            return continue_with(format!("{ERROR_PREFIX} {FILES_UNAVAILABLE}"));
        };
        let saved = service
            .generate(provider, &request)
            .and_then(|response| Ok((save_images(files, &response.images)?, response.images)));
        let (listing, images) = match saved {
            Ok(saved) => saved,
            Err(error) => return continue_with(format!("{ERROR_PREFIX} {error}")),
        };
        for bytes in &images {
            if let Err(error) = self.publish_image_card(&request.prompt, bytes) {
                return continue_with(format!("{listing}\ncard error: {error}"));
            }
        }
        continue_with(format!("{listing}\n{IMAGE_SHOWN_NOTE}"))
    }
}
