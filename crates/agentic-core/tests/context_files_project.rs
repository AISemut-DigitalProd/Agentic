use agentic_core::context_files::{
    PERSONALITY_FILENAME, PERSONALITY_HEADER, PROJECT_HEADER, load_personality_block,
    load_project_block,
};
use agentic_core::files::{HINT_FILENAME, MAX_HINT_CHARS};

#[test]
fn agents_md_in_working_folder_is_loaded_with_header() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(HINT_FILENAME), "use tabs\n").unwrap();
    let block = load_project_block(dir.path()).unwrap();
    assert!(block.starts_with(PROJECT_HEADER));
    assert!(block.ends_with("use tabs"));
}

#[test]
fn oversized_agents_md_is_capped() {
    let dir = tempfile::tempdir().unwrap();
    let huge = "x".repeat(MAX_HINT_CHARS * 3);
    std::fs::write(dir.path().join(HINT_FILENAME), huge).unwrap();
    let block = load_project_block(dir.path()).unwrap();
    assert!(block.contains("truncated"));
    assert!(block.chars().count() < MAX_HINT_CHARS + 500);
}

#[test]
fn missing_agents_md_gives_nothing() {
    let dir = tempfile::tempdir().unwrap();
    assert!(load_project_block(dir.path()).is_none());
}

#[test]
fn blank_agents_md_gives_nothing() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(HINT_FILENAME), "  \n").unwrap();
    assert!(load_project_block(dir.path()).is_none());
}

#[test]
fn personality_file_is_loaded_from_agent_config_dir() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(PERSONALITY_FILENAME), "be kind").unwrap();
    let block = load_personality_block(dir.path()).unwrap();
    assert!(block.starts_with(PERSONALITY_HEADER));
    assert!(block.ends_with("be kind"));
}

#[test]
fn missing_personality_file_gives_nothing() {
    let dir = tempfile::tempdir().unwrap();
    assert!(load_personality_block(dir.path()).is_none());
}
