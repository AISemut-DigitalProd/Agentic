use serde_json::Value;

use super::store::{AgentThread, ThreadStore};
use crate::title::{TitleSource, TitleState};

const USER_ROLE: &str = "user";
const ASSISTANT_ROLE: &str = "assistant";

impl AgentThread {
    pub fn title_state(&self) -> TitleState {
        if self.title.trim().is_empty() {
            return TitleState::new();
        }
        let source = self.title_source.unwrap_or(TitleSource::Derived);
        TitleState::restore(self.title.clone(), source)
    }

    fn apply_title(&mut self, state: &TitleState) {
        self.title = state.title().unwrap_or_default().to_string();
        self.title_source = state.source();
    }
}

impl ThreadStore {
    pub fn save_keeping_better_title(&self, thread: &AgentThread) -> Result<(), String> {
        let mut merged = thread.clone();
        if let Some(existing) = self.load(&thread.id) {
            let mut state = existing.title_state();
            let source = thread.title_source.unwrap_or(TitleSource::Derived);
            state.offer(&thread.title, source);
            merged.apply_title(&state);
            if existing.messages == merged.messages && existing.outputs == merged.outputs {
                merged.updated_at = existing.updated_at;
            }
        }
        self.save(&merged)
    }

    pub fn offer_title(&self, id: &str, title: &str, source: TitleSource) -> Result<bool, String> {
        let mut thread = self
            .load(id)
            .ok_or_else(|| format!("Unknown thread: {id}"))?;
        let mut state = thread.title_state();
        if !state.offer(title, source) {
            return Ok(false);
        }
        thread.apply_title(&state);
        self.save(&thread)?;
        Ok(true)
    }

    pub fn rename(&self, id: &str, title: &str) -> Result<bool, String> {
        self.offer_title(id, title, TitleSource::User)
    }
}

pub fn first_exchange(messages: &[Value]) -> Option<(String, String)> {
    let opener = text_of(messages, USER_ROLE, false)?;
    let reply = text_of(messages, ASSISTANT_ROLE, true).unwrap_or_default();
    Some((opener, reply))
}

fn text_of(messages: &[Value], role: &str, last: bool) -> Option<String> {
    let mut matching = messages
        .iter()
        .filter(|message| message["role"] == role)
        .filter_map(|message| message["content"].as_str())
        .filter(|text| !text.trim().is_empty());
    let found = if last {
        matching.next_back()
    } else {
        matching.next()
    };
    found.map(str::to_string)
}
