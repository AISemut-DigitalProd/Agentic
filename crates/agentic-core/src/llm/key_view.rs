use std::time::Duration;

use serde::Serialize;

use super::key_status::{KeyState, KeyStatus};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyView {
    pub reference: String,
    pub masked: String,
    pub state: &'static str,
    pub retry_in_secs: Option<u64>,
    pub uses: u64,
    pub requests_remaining: Option<u64>,
    pub tokens_remaining: Option<u64>,
}

fn state_name(state: KeyState) -> &'static str {
    match state {
        KeyState::Ready => "ready",
        KeyState::CoolingDown => "cooling_down",
        KeyState::Exhausted => "exhausted",
        KeyState::Rejected => "rejected",
    }
}

impl From<&KeyStatus> for KeyView {
    fn from(status: &KeyStatus) -> Self {
        Self {
            reference: status.reference.clone(),
            masked: status.masked.clone(),
            state: state_name(status.state),
            retry_in_secs: status.retry_in.as_ref().map(Duration::as_secs),
            uses: status.uses,
            requests_remaining: status.requests_remaining(),
            tokens_remaining: status.tokens_remaining(),
        }
    }
}
