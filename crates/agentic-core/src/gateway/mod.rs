mod allowlist;
mod approval;
pub mod channels;
mod error;
mod gate_adapter;
pub mod inbound;
mod parental_adapter;
mod platform;
mod router;
pub mod service;
pub mod telegram;
mod types;
pub mod webhook_server;

pub use allowlist::{ALLOWED_CHATS_SETTING, ChatAllowlist};
pub use approval::{
    APPROVE_BUTTON_LABEL, ApprovalResolver, DENY_BUTTON_LABEL, parse_decision,
    send_approval_request,
};
pub use error::GatewayError;
pub use gate_adapter::GateApprovals;
pub use parental_adapter::ParentalResolver;
pub use platform::MessagePlatform;
pub use router::{Gateway, PollBatch};
pub use types::{
    Button, ButtonCallback, ChatId, IncomingMessage, Photo, Update, UpdateKind, VoiceMemo,
};
