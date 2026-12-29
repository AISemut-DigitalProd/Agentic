use super::error::GatewayError;
use super::platform::MessagePlatform;
use super::types::{Button, ChatId};

pub const APPROVE_BUTTON_LABEL: &str = "Setuju";
pub const DENY_BUTTON_LABEL: &str = "Tolak";
const APPROVE_PREFIX: &str = "approve:";
const DENY_PREFIX: &str = "deny:";

pub trait ApprovalResolver: Send + Sync {
    fn resolve(&self, chat: ChatId, request_id: u64, approve: bool) -> bool;
}

pub fn parse_decision(data: &str) -> Option<(u64, bool)> {
    if let Some(id) = data.strip_prefix(APPROVE_PREFIX) {
        return id.parse().ok().map(|id| (id, true));
    }
    let id = data.strip_prefix(DENY_PREFIX)?;
    id.parse().ok().map(|id| (id, false))
}

pub fn send_approval_request(
    platform: &dyn MessagePlatform,
    chat: ChatId,
    request_id: u64,
    detail: &str,
) -> Result<(), GatewayError> {
    let buttons = [
        Button {
            label: APPROVE_BUTTON_LABEL.into(),
            data: format!("{APPROVE_PREFIX}{request_id}"),
        },
        Button {
            label: DENY_BUTTON_LABEL.into(),
            data: format!("{DENY_PREFIX}{request_id}"),
        },
    ];
    platform.send_buttons(chat, detail, &buttons)
}
