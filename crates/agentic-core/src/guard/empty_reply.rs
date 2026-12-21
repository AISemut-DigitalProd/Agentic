pub const EMPTY_REPLY_SWITCH_AFTER: u32 = 2;
pub const COSTLY_EMPTY_SWITCH_AFTER: u32 = 1;
pub const COSTLY_EMPTY_INPUT_TOKENS: u64 = 32_000;
pub const EMPTY_REPLY_ACTION: &str = "empty_reply";
pub const EMPTY_REPLY_DETAIL: &str = "model returned an empty reply";

const EMPTY_FAILURE_MARKERS: [&str; 2] = ["empty stream", "response without content"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmptyVerdict {
    RetrySameModel { streak: u32 },
    SwitchModel,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EmptyReplyGuard {
    streak: u32,
}

impl EmptyReplyGuard {
    pub fn streak(&self) -> u32 {
        self.streak
    }

    pub fn reset(&mut self) {
        self.streak = 0;
    }

    pub fn record_empty(&mut self, input_tokens: u64) -> EmptyVerdict {
        self.streak += 1;
        if self.streak < switch_threshold(input_tokens) {
            return EmptyVerdict::RetrySameModel {
                streak: self.streak,
            };
        }
        self.reset();
        EmptyVerdict::SwitchModel
    }
}

pub fn is_empty_reply(content: &str, has_tool_calls: bool) -> bool {
    !has_tool_calls && content.trim().is_empty()
}

pub fn is_empty_failure(failure: &str) -> bool {
    EMPTY_FAILURE_MARKERS
        .iter()
        .any(|marker| failure.contains(marker))
}

fn switch_threshold(input_tokens: u64) -> u32 {
    if input_tokens >= COSTLY_EMPTY_INPUT_TOKENS {
        return COSTLY_EMPTY_SWITCH_AFTER;
    }
    EMPTY_REPLY_SWITCH_AFTER
}
