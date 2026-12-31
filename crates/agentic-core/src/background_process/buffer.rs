pub const MAX_BUFFERED_BYTES: usize = 64 * 1024;

#[derive(Debug, Default)]
pub struct OutputBuffer {
    bytes: Vec<u8>,
    dropped: usize,
}

impl OutputBuffer {
    pub fn push(&mut self, chunk: &[u8]) {
        self.bytes.extend_from_slice(chunk);
        let excess = self.bytes.len().saturating_sub(MAX_BUFFERED_BYTES);
        if excess > 0 {
            self.bytes.drain(..excess);
            self.dropped += excess;
        }
    }

    pub fn take(&mut self) -> String {
        let text = String::from_utf8_lossy(&self.bytes).into_owned();
        let dropped = std::mem::take(&mut self.dropped);
        self.bytes.clear();
        match dropped {
            0 => text,
            bytes => format!("[{bytes} earlier bytes dropped]\n{text}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn take_returns_new_output_once() {
        let mut buffer = OutputBuffer::default();
        buffer.push(b"one\n");
        buffer.push(b"two\n");
        assert_eq!(buffer.take(), "one\ntwo\n");
        assert_eq!(buffer.take(), "");
    }

    #[test]
    fn overflow_keeps_the_tail_and_reports_dropped_bytes() {
        let mut buffer = OutputBuffer::default();
        buffer.push(&vec![b'a'; MAX_BUFFERED_BYTES]);
        buffer.push(b"tail");
        let text = buffer.take();
        assert!(text.starts_with("[4 earlier bytes dropped]\n"));
        assert!(text.ends_with("tail"));
    }
}
