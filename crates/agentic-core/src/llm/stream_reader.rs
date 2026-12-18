use std::time::{Duration, Instant};

use futures_util::StreamExt;

use super::chat_reply::ChatReply;
use super::chunk::Chunk;
use super::error_kind::LlmError;
use super::sse_accumulator::SseAccumulator;

pub const STREAM_IDLE_TIMEOUT: Duration = Duration::from_secs(60);
const STALLED_STREAM: &str = "stream stalled: no data received within the idle timeout";
const LINE_BREAK: u8 = b'\n';

pub type ChunkSink<'a> = dyn FnMut(Chunk) + Send + 'a;

#[derive(Debug)]
pub struct StreamFailure {
    pub error: LlmError,
    pub retry_lower_effort: bool,
}

impl From<LlmError> for StreamFailure {
    fn from(error: LlmError) -> Self {
        Self {
            error,
            retry_lower_effort: false,
        }
    }
}

enum StreamEnd {
    Completed,
    TransportFailed,
    Runaway,
}

pub async fn read_stream(
    response: reqwest::Response,
    label: String,
    reasoning_limit: Option<usize>,
    idle_timeout: Duration,
    on_chunk: &mut ChunkSink<'_>,
) -> Result<ChatReply, StreamFailure> {
    let started = Instant::now();
    let mut accumulator = SseAccumulator::new(label);
    let end = pump(
        response,
        &mut accumulator,
        reasoning_limit,
        idle_timeout,
        on_chunk,
    )
    .await?;
    accumulator.diagnostics_mut().elapsed = started.elapsed();
    let transport_ok = !matches!(end, StreamEnd::TransportFailed);
    let retry_lower_effort = matches!(end, StreamEnd::Runaway)
        || (transport_ok && accumulator.reasoning_without_answer());
    accumulator
        .finish(transport_ok)
        .map_err(|error| StreamFailure {
            error,
            retry_lower_effort,
        })
}

async fn pump(
    response: reqwest::Response,
    accumulator: &mut SseAccumulator,
    reasoning_limit: Option<usize>,
    idle_timeout: Duration,
    on_chunk: &mut ChunkSink<'_>,
) -> Result<StreamEnd, LlmError> {
    let mut pending = Vec::new();
    let mut body = response.bytes_stream();
    loop {
        let piece = match tokio::time::timeout(idle_timeout, body.next()).await {
            Err(_) => return Ok(transport_failed(accumulator, STALLED_STREAM)),
            Ok(None) => break,
            Ok(Some(piece)) => piece,
        };
        let bytes = match piece {
            Ok(bytes) => bytes,
            Err(error) => {
                return Ok(transport_failed(
                    accumulator,
                    &error.without_url().to_string(),
                ));
            }
        };
        pending.extend_from_slice(&bytes);
        while let Some(position) = pending.iter().position(|&byte| byte == LINE_BREAK) {
            let line: Vec<u8> = pending.drain(..=position).collect();
            feed(accumulator, &line, on_chunk)?;
        }
        if accumulator.exceeds_reasoning_limit(reasoning_limit) {
            accumulator.mark_runaway();
            return Ok(StreamEnd::Runaway);
        }
    }
    feed(accumulator, &pending, on_chunk)?;
    Ok(StreamEnd::Completed)
}

fn transport_failed(accumulator: &mut SseAccumulator, reason: &str) -> StreamEnd {
    accumulator.diagnostics_mut().transport_error = reason.to_string();
    StreamEnd::TransportFailed
}

fn feed(
    accumulator: &mut SseAccumulator,
    line: &[u8],
    on_chunk: &mut ChunkSink<'_>,
) -> Result<(), LlmError> {
    let text = String::from_utf8_lossy(line);
    for chunk in accumulator.feed_line(&text)? {
        on_chunk(chunk);
    }
    Ok(())
}
