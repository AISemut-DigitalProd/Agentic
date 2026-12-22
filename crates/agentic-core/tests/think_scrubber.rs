use agentic_core::llm::ThinkScrubber;

fn stream(chunks: &[&str]) -> String {
    let mut scrubber = ThinkScrubber::new();
    let mut output: String = chunks.iter().map(|chunk| scrubber.feed(chunk)).collect();
    output.push_str(&scrubber.flush());
    output
}

fn by_character(text: &str) -> String {
    let chunks: Vec<String> = text.chars().map(String::from).collect();
    let refs: Vec<&str> = chunks.iter().map(String::as_str).collect();
    stream(&refs)
}

#[test]
fn closed_block_is_removed() {
    assert_eq!(stream(&["<think>plan</think>Answer"]), "Answer");
}

#[test]
fn split_open_tag_is_held_back() {
    let mut scrubber = ThinkScrubber::new();
    assert_eq!(scrubber.feed("Hello <thi"), "Hello ");
    assert!(scrubber.is_holding());
    assert_eq!(scrubber.feed("nk>secret</think> done"), " done");
}

#[test]
fn split_close_tag_inside_block_is_recognised() {
    assert_eq!(stream(&["<think>a</th", "ink>visible"]), "visible");
}

#[test]
fn character_by_character_matches_whole_input() {
    let text = "Intro\n<think>hidden</think>Body <b>bold</b> end";
    assert_eq!(by_character(text), stream(&[text]));
    assert_eq!(by_character(text), "Intro\nBody <b>bold</b> end");
}

#[test]
fn partial_tag_that_turns_out_literal_is_released() {
    assert_eq!(stream(&["a <thi", "s is fine"]), "a <this is fine");
}

#[test]
fn flush_emits_held_tail_verbatim() {
    let mut scrubber = ThinkScrubber::new();
    assert_eq!(scrubber.feed("x < "), "x < ");
    assert_eq!(scrubber.feed("<th"), "");
    assert_eq!(scrubber.flush(), "<th");
}

#[test]
fn unterminated_block_is_discarded_on_flush() {
    assert_eq!(stream(&["Hi\n<think>never closed"]), "Hi\n");
}

#[test]
fn unterminated_open_mid_sentence_stays_literal() {
    assert_eq!(
        stream(&["Use the <think> tag to reason"]),
        "Use the <think> tag to reason"
    );
}

#[test]
fn closed_pair_mid_line_is_removed() {
    assert_eq!(stream(&["a <think>x</think> b"]), "a  b");
}

#[test]
fn orphan_close_tag_is_dropped() {
    assert_eq!(stream(&["text</think> more"]), "text more");
}

#[test]
fn tags_are_case_insensitive_and_cover_aliases() {
    assert_eq!(stream(&["<THINKING>x</THINKING>ok"]), "ok");
    assert_eq!(
        stream(&["<REASONING_SCRATCHPAD>x</REASONING_SCRATCHPAD>ok"]),
        "ok"
    );
    assert_eq!(stream(&["<thought>x</thought>ok"]), "ok");
}

#[test]
fn reset_clears_state_between_turns() {
    let mut scrubber = ThinkScrubber::new();
    scrubber.feed("<think>half");
    scrubber.reset();
    assert_eq!(scrubber.feed("fresh"), "fresh");
}

#[test]
fn multibyte_text_survives_splitting() {
    assert_eq!(by_character("héllo\n<think>ü</think>wörld"), "héllo\nwörld");
}
