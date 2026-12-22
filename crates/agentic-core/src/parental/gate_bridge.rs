use super::approval_queue::{ApprovalKind, ApprovalQueue, ApprovalStatus};
use super::error::ParentalError;
use crate::approval::{ConsentRequest, GateDecision, Risk};

const PURCHASE_WORDS: [&str; 5] = ["buy", "purchase", "checkout", "pay", "order"];
const DOWNLOAD_WORDS: [&str; 2] = ["download", "install"];
const MESSAGE_WORDS: [&str; 5] = ["send", "email", "message", "post", "reply"];
const PERSONAL_DATA_WORDS: [&str; 4] = ["fill", "form", "type", "personal"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChildGate {
    Allow,
    Wait { request_id: u64 },
}

impl ChildGate {
    pub fn decision(self) -> GateDecision {
        match self {
            Self::Allow => GateDecision::Allow,
            Self::Wait { .. } => GateDecision::Ask,
        }
    }
}

pub fn classify_tool(tool: &str) -> ApprovalKind {
    let name = tool.to_ascii_lowercase();
    let has = |words: &[&str]| words.iter().any(|word| name.contains(word));
    if has(&PURCHASE_WORDS) {
        return ApprovalKind::Purchase;
    }
    if has(&DOWNLOAD_WORDS) {
        return ApprovalKind::Download;
    }
    if has(&MESSAGE_WORDS) {
        return ApprovalKind::SendMessage;
    }
    if has(&PERSONAL_DATA_WORDS) {
        return ApprovalKind::PersonalData;
    }
    ApprovalKind::OutsideAllowList
}

pub fn gate_child_action(
    queue: &ApprovalQueue,
    request: &ConsentRequest,
    ttl_secs: u64,
    now: u64,
) -> Result<ChildGate, ParentalError> {
    if request.risk == Risk::Read {
        return Ok(ChildGate::Allow);
    }
    let detail = format!("{} on {}", request.tool, request.host);
    resolve_request(queue, classify_tool(&request.tool), &detail, ttl_secs, now)
}

pub fn request_outside_allow_list(
    queue: &ApprovalQueue,
    host: &str,
    ttl_secs: u64,
    now: u64,
) -> Result<ChildGate, ParentalError> {
    let detail = format!("open site {host}");
    resolve_request(
        queue,
        ApprovalKind::OutsideAllowList,
        &detail,
        ttl_secs,
        now,
    )
}

fn resolve_request(
    queue: &ApprovalQueue,
    kind: ApprovalKind,
    detail: &str,
    ttl_secs: u64,
    now: u64,
) -> Result<ChildGate, ParentalError> {
    let matching = queue
        .all()
        .into_iter()
        .filter(|entry| entry.kind == kind && entry.detail == detail);
    for entry in matching {
        match queue.status(entry.id, now) {
            Some(ApprovalStatus::Approved) if queue.consume(entry.id, now)? => {
                return Ok(ChildGate::Allow);
            }
            Some(ApprovalStatus::Pending) => {
                return Ok(ChildGate::Wait {
                    request_id: entry.id,
                });
            }
            _ => {}
        }
    }
    let request_id = queue.submit(kind, detail, now, ttl_secs)?;
    Ok(ChildGate::Wait { request_id })
}
