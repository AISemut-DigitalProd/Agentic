use std::collections::HashSet;

use super::types::ChatId;

pub const ALLOWED_CHATS_SETTING: &str = "gateway_allowed_chats";
const CHAT_SEPARATOR: char = ',';

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChatAllowlist {
    chats: HashSet<i64>,
}

impl ChatAllowlist {
    pub fn new(chats: impl IntoIterator<Item = i64>) -> Self {
        Self {
            chats: chats.into_iter().collect(),
        }
    }

    pub fn from_csv(text: &str) -> Self {
        Self::new(
            text.split(CHAT_SEPARATOR)
                .filter_map(|part| part.trim().parse().ok()),
        )
    }

    pub fn allows(&self, chat: ChatId) -> bool {
        self.chats.contains(&chat.0)
    }
}
