use std::sync::{Arc, Mutex, PoisonError};

use serde_json::Value;
use tokio::runtime::Handle;

use super::ports::LlmPort;
use super::reply_slot::{ReplySlot, fill_slot};
use crate::llm::{ChatRequest, Chunk, LlmClient};

pub type StreamSink = Arc<Mutex<String>>;

pub struct LlmBridge {
    client: Arc<LlmClient>,
    runtime: Handle,
    request_template: ChatRequest,
    stream_sink: StreamSink,
}

impl LlmBridge {
    pub fn new(client: Arc<LlmClient>, runtime: Handle, request_template: ChatRequest) -> Self {
        Self {
            client,
            runtime,
            request_template,
            stream_sink: StreamSink::default(),
        }
    }

    pub fn stream_sink(&self) -> StreamSink {
        Arc::clone(&self.stream_sink)
    }
}

impl LlmPort for LlmBridge {
    fn start(&self, messages: Vec<Value>, sink: ReplySlot) {
        let client = Arc::clone(&self.client);
        let stream = self.stream_sink();
        let request = ChatRequest {
            messages,
            ..self.request_template.clone()
        };
        self.runtime.spawn(async move {
            let result = client
                .chat_stream(request, |chunk| append_chunk(&stream, chunk))
                .await;
            fill_slot(&sink, result);
        });
    }
}

fn append_chunk(stream: &StreamSink, chunk: Chunk) {
    let text = match chunk {
        Chunk::Reasoning(text) | Chunk::Content(text) => text,
    };
    stream
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push_str(&text);
}
