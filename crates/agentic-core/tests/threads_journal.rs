use agentic_core::threads::Journal;
use tempfile::tempdir;

#[test]
fn recent_texts_returns_the_newest_in_order() {
    let dir = tempdir().unwrap();
    let journal = Journal::at(dir.path().join("prompts.jsonl"));
    for index in 0..8 {
        journal.append_text(&format!("prompt {index}"));
    }
    assert_eq!(
        journal.recent_texts(3),
        ["prompt 5", "prompt 6", "prompt 7"]
    );
}

#[test]
fn recent_texts_reaches_past_the_first_tail_window() {
    let dir = tempdir().unwrap();
    let journal = Journal::at(dir.path().join("prompts.jsonl"));
    journal.append_text("oldest");
    let filler = "x".repeat(40_000);
    journal.append_text(&filler);
    journal.append_text(&filler);
    let texts = journal.recent_texts(3);
    assert_eq!(texts.len(), 3);
    assert_eq!(texts[0], "oldest");
}

#[test]
fn recent_texts_skips_malformed_lines_and_missing_files() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("prompts.jsonl");
    assert!(Journal::at(path.clone()).recent_texts(5).is_empty());
    std::fs::write(&path, "garbage\n{\"text\":\"kept\"}\n{broken").unwrap();
    assert_eq!(Journal::at(path).recent_texts(5), ["kept"]);
}
