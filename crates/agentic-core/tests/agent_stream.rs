use agentic_core::agent::StreamBuffer;
use agentic_core::llm::Chunk;

#[test]
fn stream_buffer_trims_each_channel_to_last_4000() {
    let mut b = StreamBuffer::default();
    b.push(Chunk::Reasoning("a".repeat(8001)));
    b.push(Chunk::Content("c".into()));
    let (think, content) = b.take_if_dirty().unwrap();
    assert_eq!(think.len(), 4000);
    assert_eq!(content, "c");
    assert!(b.take_if_dirty().is_none());
}

#[test]
fn trimming_respects_char_boundaries() {
    let mut b = StreamBuffer::default();
    b.push(Chunk::Content("é".repeat(8001)));
    assert_eq!(b.content.chars().count(), 4000);
}

#[test]
fn clear_empties_channels_and_dirty_flag() {
    let mut b = StreamBuffer::default();
    b.push(Chunk::Reasoning("x".into()));
    b.clear();
    assert!(b.take_if_dirty().is_none());
    assert!(b.reasoning.is_empty());
}
