use std::sync::{Arc, Mutex};

use crate::llm::Chunk;

pub const STREAM_CHANNEL_MAX: usize = 8000;
pub const STREAM_CHANNEL_KEEP: usize = 4000;

pub type StreamSink = Arc<Mutex<StreamBuffer>>;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StreamBuffer {
    pub reasoning: String,
    pub content: String,
    pub dirty: bool,
}

impl StreamBuffer {
    pub fn push(&mut self, chunk: Chunk) {
        let channel = match chunk {
            Chunk::Reasoning(text) => {
                self.reasoning.push_str(&text);
                &mut self.reasoning
            }
            Chunk::Content(text) => {
                self.content.push_str(&text);
                &mut self.content
            }
        };
        trim_to_tail(channel);
        self.dirty = true;
    }

    pub fn take_if_dirty(&mut self) -> Option<(String, String)> {
        if !self.dirty {
            return None;
        }
        self.dirty = false;
        Some((self.reasoning.clone(), self.content.clone()))
    }

    pub fn clear(&mut self) {
        self.reasoning.clear();
        self.content.clear();
        self.dirty = false;
    }
}

fn trim_to_tail(channel: &mut String) {
    let count = channel.chars().count();
    if count <= STREAM_CHANNEL_MAX {
        return;
    }
    if let Some((start, _)) = channel.char_indices().nth(count - STREAM_CHANNEL_KEEP) {
        channel.drain(..start);
    }
}
