use serde_json::{Value, json};

use crate::marks::{MarkSnapshot, MarkStore, reject_mark_action, render_marks};
use crate::screen_diff::{ScreenSnapshot, describe_change};

const CHANGE_HEADER: &str = "Perubahan layar sejak aksi terakhir:";

#[derive(Debug, Default)]
pub struct ScreenState {
    marks: MarkStore,
    previous: Option<ScreenSnapshot>,
    change: String,
}

impl ScreenState {
    pub fn ingest(&mut self, raw: &str) -> Vec<Value> {
        let mut messages = Vec::new();
        self.change.clear();
        if let Some(snapshot) = MarkSnapshot::parse(raw) {
            let rendered = render_marks(&snapshot);
            self.marks.update(snapshot);
            messages.extend(rendered.map(user_message));
        }
        if let Some(current) = ScreenSnapshot::parse(raw)
            && let Some(previous) = self.previous.replace(current.clone())
        {
            self.change = describe_change(&previous, &current);
            messages.push(user_message(format!("{CHANGE_HEADER}\n{}", self.change)));
        }
        messages
    }

    pub fn change(&self) -> &str {
        &self.change
    }

    pub fn reject(&self, action: &Value) -> Option<String> {
        reject_mark_action(&self.marks, action)
    }
}

fn user_message(content: String) -> Value {
    json!({"role": "user", "content": content})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen_diff::NO_CHANGE;

    fn page(snapshot: u64, label: &str) -> String {
        json!({
            "url": "https://shop.test",
            "snapshot": snapshot,
            "marks": [{"n": 1, "role": "button", "label": label, "x": 10, "y": 20}],
        })
        .to_string()
    }

    #[test]
    fn first_page_renders_marks_without_change() {
        let mut state = ScreenState::default();
        let messages = state.ingest(&page(1, "Bayar"));
        assert_eq!(messages.len(), 1);
        assert!(messages[0]["content"].as_str().unwrap().contains("Bayar"));
        assert!(state.change().is_empty());
    }

    #[test]
    fn identical_page_reports_no_change() {
        let mut state = ScreenState::default();
        state.ingest(&page(1, "Bayar"));
        let messages = state.ingest(&page(2, "Bayar"));
        assert_eq!(state.change(), NO_CHANGE);
        assert!(
            messages.last().unwrap()["content"]
                .as_str()
                .unwrap()
                .contains(NO_CHANGE)
        );
    }

    #[test]
    fn changed_page_reports_difference() {
        let mut state = ScreenState::default();
        state.ingest(&page(1, "Bayar"));
        state.ingest(&page(2, "Batal"));
        assert!(state.change().contains("Batal"));
    }

    #[test]
    fn stale_mark_is_rejected_after_new_snapshot() {
        let mut state = ScreenState::default();
        state.ingest(&page(1, "Bayar"));
        state.ingest(&page(2, "Bayar"));
        let action = json!({"selector": "[data-agentic-mark=\"1\"]", "mark": 1, "snapshot": 1});
        assert!(state.reject(&action).is_some());
        let fresh = json!({"selector": "[data-agentic-mark=\"1\"]", "mark": 1, "snapshot": 2});
        assert!(state.reject(&fresh).is_none());
    }
}
