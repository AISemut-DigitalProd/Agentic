use agentic_core::agent::{AgentState, DEFAULT_MAX_STEPS, push_observation};
use serde_json::json;

#[test]
fn observation_goes_to_active_tool_call() {
    let mut state = AgentState {
        active_tool_call_id: Some("call_0".into()),
        ..Default::default()
    };
    push_observation(&mut state, "clicked");
    assert_eq!(
        state.messages.last().unwrap(),
        &json!({"role":"tool","tool_call_id":"call_0","content":"clicked"})
    );
    assert!(state.active_tool_call_id.is_none());
}

#[test]
fn observation_without_tool_call_is_user_message() {
    let mut state = AgentState::default();
    push_observation(&mut state, "page loaded");
    assert_eq!(
        state.messages.last().unwrap(),
        &json!({"role":"user","content":"page loaded"})
    );
}

#[test]
fn default_soft_step_limit_is_90() {
    let state = AgentState::default();
    assert_eq!(state.max_steps, DEFAULT_MAX_STEPS);
    assert_eq!(DEFAULT_MAX_STEPS, 90);
    assert!(!state.running && !state.llm_in_flight);
    assert!(state.reply.lock().unwrap().is_none());
}
