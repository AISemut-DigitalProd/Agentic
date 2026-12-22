use std::sync::Arc;
use std::time::Instant;

use super::runner::{ExternalRunner, run_in_background};
use super::transcribe::{AudioTranscriber, TRANSCRIBE_INSTALL_HINT};
use crate::agent::{CompletionEvent, Failure, Observation, ToolTrace};
use crate::memory::{PageIndex, index_transcript};
use crate::safety::fence_untrusted_content;

const TOOL_NAME: &str = "transcribe_tab";
const MISSING_TOOLS_MARKER: &str = "whisper.cpp and ffmpeg";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TranscribeRequest {
    pub source: String,
    pub title: String,
}

pub fn transcribe_observation(
    request: &TranscribeRequest,
    result: Result<String, String>,
    indexed: bool,
    now: Instant,
) -> Observation {
    match result {
        Ok(text) => {
            let note = if indexed {
                "Transcript indexed for page_search."
            } else {
                "Transcript was not indexed."
            };
            Observation::new(
                format!(
                    "Transcript of '{}'. {note}\n{}",
                    request.title,
                    fence_untrusted_content(TOOL_NAME, &text)
                ),
                now,
            )
            .traced(ToolTrace::Succeeded(TOOL_NAME.into()))
        }
        Err(error) if error.contains(MISSING_TOOLS_MARKER) => {
            let report = format!(
                "transcribe_tab unavailable: {TRANSCRIBE_INSTALL_HINT} Do not retry blindly; ask the user to install them."
            );
            Observation::new(report.clone(), now)
                .traced(ToolTrace::Failed(TOOL_NAME.into(), report))
        }
        Err(error) => {
            let report = format!("transcribe_tab '{}' error: {error}", request.title);
            let failure = Failure {
                key: TOOL_NAME.into(),
                detail: report.clone(),
            };
            Observation::new(report, now).failed(Some(failure))
        }
    }
}

fn index_result(index: Option<&PageIndex>, request: &TranscribeRequest, text: &str) -> bool {
    index
        .and_then(|index| index_transcript(index, &request.source, &request.title, text).ok())
        .unwrap_or(false)
}

impl ExternalRunner {
    pub fn spawn_transcription(
        &self,
        transcriber: Arc<dyn AudioTranscriber>,
        index: Option<PageIndex>,
        request: TranscribeRequest,
    ) {
        let completions = self.completions.clone();
        run_in_background(move || {
            let result = transcriber.transcribe(&request.source);
            let indexed = result
                .as_ref()
                .is_ok_and(|text| index_result(index.as_ref(), &request, text));
            let observation = transcribe_observation(&request, result, indexed, Instant::now());
            let _ = completions.send(CompletionEvent::Observation(observation));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;
    use std::time::Duration;

    struct Canned(Result<String, String>);

    impl AudioTranscriber for Canned {
        fn transcribe(&self, _source: &str) -> Result<String, String> {
            self.0.clone()
        }
    }

    fn request() -> TranscribeRequest {
        TranscribeRequest {
            source: "/a/lecture.mp3".into(),
            title: "lecture.mp3".into(),
        }
    }

    fn runner() -> (ExternalRunner, std::sync::mpsc::Receiver<CompletionEvent>) {
        let (sender, receiver) = channel();
        let runner = ExternalRunner {
            completions: sender,
            opencli_dirs: Vec::new(),
            paperbanana_roots: Vec::new(),
        };
        (runner, receiver)
    }

    fn received_text(receiver: &std::sync::mpsc::Receiver<CompletionEvent>) -> String {
        match receiver.recv_timeout(Duration::from_secs(5)).unwrap() {
            CompletionEvent::Observation(observation) => observation.text,
            _ => panic!("expected an observation"),
        }
    }

    #[test]
    fn success_is_fenced_indexed_and_sent() {
        let dir = tempfile::tempdir().unwrap();
        let (runner, receiver) = runner();
        let text = "[00:00-00:30] Chlorophyll absorbs red and blue light during photosynthesis.";
        runner.spawn_transcription(
            Arc::new(Canned(Ok(text.into()))),
            Some(PageIndex::in_dir(dir.path())),
            request(),
        );
        let observation = received_text(&receiver);
        assert!(observation.contains("indexed for page_search"));
        assert!(observation.contains("Chlorophyll"));
        assert_eq!(PageIndex::in_dir(dir.path()).pages().len(), 1);
    }

    #[test]
    fn missing_tools_return_the_install_hint() {
        let (runner, receiver) = runner();
        runner.spawn_transcription(
            Arc::new(Canned(Err(TRANSCRIBE_INSTALL_HINT.into()))),
            None,
            request(),
        );
        let observation = received_text(&receiver);
        assert!(observation.contains("sudo apt install ffmpeg"));
    }

    #[test]
    fn other_errors_are_reported_as_failures() {
        let observation = transcribe_observation(
            &request(),
            Err("ffmpeg exploded".into()),
            false,
            Instant::now(),
        );
        assert!(observation.text.contains("ffmpeg exploded"));
    }
}
