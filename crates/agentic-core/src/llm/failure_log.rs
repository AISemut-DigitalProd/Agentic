use super::client::ChatRequest;
use crate::diagnostics::{log_ai_error, with_ai_log_hint};

const STREAM_STAGE: &str = "chat_stream";
const ONCE_STAGE: &str = "chat";

pub(super) fn report_failure(request: &ChatRequest, streaming: bool, summary: &str) -> String {
    let stage = if streaming { STREAM_STAGE } else { ONCE_STAGE };
    log_ai_error(stage, &request_context(request, summary));
    with_ai_log_hint(summary)
}

fn request_context(request: &ChatRequest, summary: &str) -> String {
    let request_chars: usize = request
        .messages
        .iter()
        .map(|message| message.to_string().len())
        .sum();
    let models: Vec<&str> = request
        .models
        .iter()
        .map(|spec| spec.label.as_str())
        .collect();
    format!(
        "models=[{}] tools={} messages={} request_chars={request_chars} effort={} {summary}",
        models.join(","),
        request.tools.len(),
        request.messages.len(),
        request.global_effort.unwrap_or_default()
    )
}
