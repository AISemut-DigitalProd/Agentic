use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread::sleep;
use std::time::{Duration, Instant};

use serde_json::Value;

use super::event::Recording;
use super::parse::parse_skill_answer;
use super::prompt::build_messages;
use crate::agent::{LlmPort, ReplySlot, take_slot};
use crate::skills::library::SkillLibrary;

pub const LEARN_TIMEOUT_SECS: u64 = 180;
pub const LEARN_POLL_MS: u64 = 50;
const LEARN_TIMED_OUT: &str =
    "Model AI tidak menjawab tepat waktu. Coba lagi atau pilih model lain.";

pub fn learn_from_recording<L: LlmPort + ?Sized>(
    llm: &L,
    library: &SkillLibrary,
    recording: &Recording,
) -> Result<PathBuf, String> {
    let slot: ReplySlot = Arc::new(Mutex::new(None));
    request_answer(llm, build_messages(recording), &slot);
    let reply = wait_for_reply(&slot)?;
    let demonstrated = parse_skill_answer(&reply)?;
    library.save_demonstrated(&demonstrated)
}

fn request_answer<L: LlmPort + ?Sized>(llm: &L, messages: Vec<Value>, slot: &ReplySlot) {
    if !llm.ask_side(messages.clone(), slot.clone()) {
        llm.start(messages, slot.clone());
    }
}

fn wait_for_reply(slot: &ReplySlot) -> Result<String, String> {
    let deadline = Instant::now() + Duration::from_secs(LEARN_TIMEOUT_SECS);
    while Instant::now() < deadline {
        if let Some(result) = take_slot(slot) {
            return result.map(|reply| reply.content);
        }
        sleep(Duration::from_millis(LEARN_POLL_MS));
    }
    Err(LEARN_TIMED_OUT.into())
}
