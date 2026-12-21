use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::checkpoint::run_checkpoint::RunCheckpoint;

pub(super) const SYSTEM_ROLE: &str = "system";
const USER_ROLE: &str = "user";
const DIGEST_SEPARATOR: &str = "\0";
const DONE_STATUS: &str = "done";
const UNFINISHED_STATUS: &str = "unfinished";

pub(super) fn message_text(message: &Value) -> String {
    match &message["content"] {
        Value::String(text) => text.clone(),
        Value::Array(parts) => parts
            .iter()
            .filter_map(|part| part["text"].as_str())
            .collect::<Vec<_>>()
            .join(" "),
        _ => String::new(),
    }
}

pub(super) fn message_role(message: &Value) -> &str {
    message["role"].as_str().unwrap_or_default()
}

pub(super) fn is_conversation(message: &Value) -> bool {
    message_role(message) != SYSTEM_ROLE
}

pub(super) fn message_digest(message: &Value) -> String {
    let material = format!(
        "{}{DIGEST_SEPARATOR}{}",
        message_role(message),
        message_text(message)
    );
    URL_SAFE_NO_PAD.encode(Sha256::digest(material.as_bytes()))
}

pub(super) fn task_position(run: &RunCheckpoint) -> Option<usize> {
    run.messages
        .iter()
        .position(|message| message_role(message) == USER_ROLE && message_text(message) == run.task)
}

pub(super) fn anchor_digest(run: &RunCheckpoint, carried_end: usize) -> Option<String> {
    run.messages[..carried_end]
        .iter()
        .rev()
        .find(|message| is_conversation(message))
        .map(message_digest)
}

pub(super) fn status_label(done: bool) -> &'static str {
    if done { DONE_STATUS } else { UNFINISHED_STATUS }
}
