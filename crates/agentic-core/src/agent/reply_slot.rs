use std::sync::{Arc, Mutex, PoisonError};

use crate::llm::ChatReply;

pub type ReplyResult = Result<ChatReply, String>;
pub type ReplySlot = Arc<Mutex<Option<ReplyResult>>>;

pub fn fill_slot(slot: &ReplySlot, reply: ReplyResult) {
    *slot.lock().unwrap_or_else(PoisonError::into_inner) = Some(reply);
}

pub fn take_slot(slot: &ReplySlot) -> Option<ReplyResult> {
    slot.lock().unwrap_or_else(PoisonError::into_inner).take()
}
