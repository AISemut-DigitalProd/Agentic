#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;

use std::time::Instant;

use agentic_core::agent::{AgentState, apply_reply};
use agentic_core::llm::ChatReply;
use recording_ui::RecordingUi;
use replies::reply_with_calls;

const NARRATION_MARK: &str = "💬 ";
const NARRATION: &str = "Let me check the pricing page first.";

fn narrated_lines(content: &str) -> Vec<String> {
    let mut state = AgentState {
        running: true,
        llm_in_flight: true,
        ..Default::default()
    };
    let reply = ChatReply {
        content: content.into(),
        ..reply_with_calls(&["navigate"])
    };
    let ui = RecordingUi::default();
    apply_reply(&mut state, Ok(reply), Instant::now(), &ui);
    ui.lines()
        .into_iter()
        .filter(|line| line.starts_with(NARRATION_MARK))
        .collect()
}

#[test]
fn prose_next_to_tool_calls_is_shown_as_narration() {
    let lines = narrated_lines(&format!("  {NARRATION}\n"));
    assert_eq!(lines, vec![format!("{NARRATION_MARK}{NARRATION}")]);
}

#[test]
fn empty_content_next_to_tool_calls_is_not_narrated() {
    assert!(narrated_lines("   ").is_empty());
}

#[test]
fn json_content_next_to_tool_calls_is_not_narrated() {
    assert!(narrated_lines(r#"{"action":"navigate","url":"https://example.com"}"#).is_empty());
}
