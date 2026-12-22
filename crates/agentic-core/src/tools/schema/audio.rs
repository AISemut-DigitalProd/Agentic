use serde_json::{Value, json};

use super::builder::tool;

pub(super) fn audio_tools() -> Vec<Value> {
    vec![tool(
        "transcribe_tab",
        "Transcribe audio to timestamped text (e.g. [00:30-01:00] ...) with local ffmpeg and whisper.cpp, then index it so page_search can find it. Uses the current tab's media URL, or a local audio/video file when path is given. Runs in the background; returns an install hint when whisper or ffmpeg is missing.",
        json!({
            "path": { "type": "string", "description": "Local audio/video file path; omit to use the current tab" }
        }),
        &[],
    )]
}
