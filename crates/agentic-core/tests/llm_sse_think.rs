use agentic_core::llm::{Chunk, SseAccumulator};
use serde_json::json;

fn content_line(text: &str) -> String {
    let event = json!({"choices": [{"delta": {"content": text}}]});
    format!("data: {event}")
}

fn streamed_content(acc: &mut SseAccumulator, pieces: &[&str]) -> String {
    let mut streamed = String::new();
    for piece in pieces {
        for chunk in acc.feed_line(&content_line(piece)).unwrap() {
            if let Chunk::Content(text) = chunk {
                streamed.push_str(&text);
            }
        }
    }
    streamed
}

#[test]
fn think_tags_never_reach_streamed_or_final_content() {
    let mut acc = SseAccumulator::new("m".into());
    let streamed = streamed_content(&mut acc, &["<thi", "nk>secret plan</th", "ink>Hel", "lo"]);
    assert_eq!(streamed, "Hello");
    assert_eq!(acc.finish(true).unwrap().content, "Hello");
}

#[test]
fn held_partial_tag_is_flushed_into_final_content() {
    let mut acc = SseAccumulator::new("m".into());
    assert_eq!(streamed_content(&mut acc, &["a <thi"]), "a ");
    assert_eq!(acc.finish(true).unwrap().content, "a <thi");
}

#[test]
fn think_only_stream_counts_as_empty() {
    let mut acc = SseAccumulator::new("m".into());
    streamed_content(&mut acc, &["<think>only thoughts</think>"]);
    assert!(acc.finish(true).is_err());
}

#[test]
fn each_accumulator_starts_with_a_fresh_scrubber() {
    let mut first = SseAccumulator::new("m".into());
    streamed_content(&mut first, &["<think>unterminated"]);
    let mut second = SseAccumulator::new("m".into());
    assert_eq!(streamed_content(&mut second, &["clean"]), "clean");
}
