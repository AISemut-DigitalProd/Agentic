use std::path::Path;
use std::sync::Arc;

use serde_json::Value;

use super::builtin_external::EXTERNAL_UNAVAILABLE;
use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::external::{AudioTranscriber, TranscribeRequest};
use crate::ui_text;

pub const TRANSCRIBE_NEEDS_SOURCE: &str =
    "transcribe_tab needs a local audio/video file path, or an open tab with a media page.";
const FALLBACK_TITLE: &str = "audio";

fn title_for(source: &str) -> String {
    Path::new(source)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(FALLBACK_TITLE)
        .to_string()
}

fn continue_with(observation: String) -> ActionOutcome {
    ActionOutcome::Continue { observation }
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn with_transcriber(mut self, transcriber: Arc<dyn AudioTranscriber>) -> Self {
        self.transcriber = Some(transcriber);
        self
    }

    fn transcribe_source(&self, action: &Value) -> Option<String> {
        action["path"]
            .as_str()
            .map(str::trim)
            .filter(|path| !path.is_empty())
            .map(str::to_string)
            .or_else(|| self.executor.page_view().map(|view| view.url))
    }

    pub(super) fn transcribe_tab(&mut self, action: &Value) -> ActionOutcome {
        let (Some(runner), Some(transcriber)) = (self.external.clone(), self.transcriber.clone())
        else {
            return continue_with(EXTERNAL_UNAVAILABLE.into());
        };
        let Some(source) = self.transcribe_source(action) else {
            return continue_with(TRANSCRIBE_NEEDS_SOURCE.into());
        };
        self.ui.log(&ui_text::render(
            ui_text::TRANSCRIBE_LOG,
            &[("source", &source)],
        ));
        let index = self.memory.as_ref().map(|memory| memory.page_index());
        let title = title_for(&source);
        runner.spawn_transcription(transcriber, index, TranscribeRequest { source, title });
        ActionOutcome::Async
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_uses_the_file_name() {
        assert_eq!(title_for("/a/b/talk.mp3"), "talk.mp3");
    }

    #[test]
    fn title_falls_back_for_bare_urls_without_a_name() {
        assert_eq!(title_for(""), FALLBACK_TITLE);
    }
}
