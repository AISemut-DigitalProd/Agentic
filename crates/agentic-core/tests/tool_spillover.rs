use std::fs;
use std::path::Path;

use agentic_core::agent::{AgentState, push_observation};
use agentic_core::context::{
    SPILLOVER_DIR, SPILLOVER_PREVIEW_CHARS, SPILLOVER_THRESHOLD_CHARS, TURN_BUDGET_CHARS,
    truncate_head_tail,
};
use serde_json::{Value, json};
use tempfile::tempdir;

const TOOL_CALL_ID: &str = "call_1";
const RUN_FILE_NAME: &str = "run-1.json";
const MARKER_START: &str = "... [OUTPUT TRUNCATED";
const HALF_CHARS: usize = 500;
const KEEP_CHARS: usize = 100;
const HEAD_CHARS: usize = 40;
const TAIL_CHARS: usize = 60;
const ALPHABET_LEN: usize = 26;
const MULTIBYTE_CHARS: usize = 1000;
const SMALL_KEEP_CHARS: usize = 10;

fn big_text(chars: usize) -> String {
    (0..chars)
        .map(|index| char::from(b'a' + (index % ALPHABET_LEN) as u8))
        .collect()
}

fn state_with_run_file(runs_dir: Option<&Path>) -> AgentState {
    let mut state = AgentState::default();
    state.run_file = runs_dir.map(|dir| dir.join(RUN_FILE_NAME));
    state.active_tool_call_id = Some(TOOL_CALL_ID.to_string());
    state
}

fn last_content(state: &AgentState) -> String {
    state.messages.last().unwrap()["content"]
        .as_str()
        .unwrap()
        .to_string()
}

fn spill_files(runs_dir: &Path) -> Vec<std::path::PathBuf> {
    fs::read_dir(runs_dir.join(SPILLOVER_DIR))
        .map(|entries| entries.map(|entry| entry.unwrap().path()).collect())
        .unwrap_or_default()
}

#[test]
fn truncate_keeps_forty_percent_head_and_sixty_percent_tail() {
    let text = format!("{}{}", "H".repeat(HALF_CHARS), "T".repeat(HALF_CHARS));
    let truncated = truncate_head_tail(&text, KEEP_CHARS);
    assert!(truncated.starts_with(&format!("{}\n\n{MARKER_START}", "H".repeat(HEAD_CHARS))));
    assert!(truncated.ends_with(&format!("] ...\n\n{}", "T".repeat(TAIL_CHARS))));
    assert_eq!(truncated.matches(MARKER_START).count(), 1);
    assert!(truncated.contains("900 chars omitted out of 1000 total"));
}

#[test]
fn truncate_leaves_short_text_and_handles_multibyte_chars() {
    assert_eq!(truncate_head_tail("pendek", KEEP_CHARS), "pendek");
    let text = "é".repeat(MULTIBYTE_CHARS);
    let truncated = truncate_head_tail(&text, SMALL_KEEP_CHARS);
    assert!(truncated.starts_with("éééé\n\n"));
    assert!(truncated.ends_with("\n\néééééé"));
}

#[test]
fn small_result_passes_through_untouched() {
    let mut state = state_with_run_file(None);
    push_observation(&mut state, "ok: clicked");
    assert_eq!(
        state.messages.last().unwrap(),
        &json!({"role": "tool", "tool_call_id": TOOL_CALL_ID, "content": "ok: clicked"})
    );
    assert_eq!(state.obs_store.get("obs#1"), None);
}

#[test]
fn large_result_spills_to_runs_dir_and_stays_recallable() {
    let dir = tempdir().unwrap();
    let text = big_text(SPILLOVER_THRESHOLD_CHARS * 2);
    let mut state = state_with_run_file(Some(dir.path()));
    push_observation(&mut state, text.clone());
    let content = last_content(&state);
    let files = spill_files(dir.path());
    assert_eq!(files.len(), 1);
    assert_eq!(fs::read_to_string(&files[0]).unwrap(), text);
    assert!(content.starts_with("[obs#1] Tool result too large"));
    assert!(content.contains(&files[0].display().to_string()));
    assert!(content.contains("recall_observation(id=\"obs#1\")"));
    assert_eq!(content.matches(MARKER_START).count(), 1);
    assert!(content.chars().count() < SPILLOVER_PREVIEW_CHARS * 2);
    assert_eq!(state.obs_store.get("obs#1"), Some(text.as_str()));
    assert_eq!(state.messages.last().unwrap()["tool_call_id"], TOOL_CALL_ID);
}

#[test]
fn without_run_file_result_is_only_truncated() {
    let text = big_text(SPILLOVER_THRESHOLD_CHARS + 1);
    let mut state = state_with_run_file(None);
    push_observation(&mut state, text.clone());
    let content = last_content(&state);
    assert!(content.contains("Only a truncated snippet is shown."));
    assert!(!content.contains("saved to"));
    assert_eq!(state.obs_store.get("obs#1"), Some(text.as_str()));
}

#[test]
fn same_input_gives_byte_identical_output() {
    let dir = tempdir().unwrap();
    let text = big_text(SPILLOVER_THRESHOLD_CHARS * 3);
    let mut first = state_with_run_file(Some(dir.path()));
    let mut second = state_with_run_file(Some(dir.path()));
    push_observation(&mut first, text.clone());
    push_observation(&mut second, text);
    assert_eq!(first.messages, second.messages);
    assert_eq!(spill_files(dir.path()).len(), 1);
}

#[test]
fn turn_budget_spills_mid_sized_results_until_next_assistant_reply() {
    let dir = tempdir().unwrap();
    let mid_sized = big_text(SPILLOVER_THRESHOLD_CHARS);
    let mut state = state_with_run_file(Some(dir.path()));
    let results_per_budget = TURN_BUDGET_CHARS / SPILLOVER_THRESHOLD_CHARS;
    for _ in 0..results_per_budget {
        push_observation(&mut state, mid_sized.clone());
        assert_eq!(last_content(&state), mid_sized);
    }
    push_observation(&mut state, mid_sized.clone());
    assert!(last_content(&state).starts_with("[obs#1]"));
    state
        .messages
        .push(json!({"role": "assistant", "content": "next"}));
    push_observation(&mut state, mid_sized.clone());
    assert_eq!(last_content(&state), mid_sized);
}

#[test]
fn image_messages_do_not_count_toward_the_turn_budget() {
    let mut state = state_with_run_file(None);
    let image = json!([{"type": "image_url", "image_url": {"url": big_text(TURN_BUDGET_CHARS)}}]);
    state
        .messages
        .push(json!({"role": "user", "content": image}));
    push_observation(&mut state, big_text(SPILLOVER_THRESHOLD_CHARS));
    assert!(
        matches!(state.messages.last().unwrap()["content"], Value::String(ref text) if !text.starts_with("[obs#"))
    );
    assert_eq!(state.messages[0]["content"], image);
}
