use std::sync::{Mutex, MutexGuard, PoisonError};

use serde_json::{Value, json};

const URL_KEY: &str = "url";
const EVENTS_KEY: &str = "events";
const NAVIGATE_KIND: &str = "navigate";

#[derive(Debug, Default)]
struct CarriedState {
    start_url: String,
    events: Vec<Value>,
}

#[derive(Debug, Default)]
pub struct CarriedEvents {
    state: Mutex<CarriedState>,
}

impl CarriedEvents {
    pub fn clear(&self) {
        *self.lock() = CarriedState::default();
    }

    pub fn absorb_script_result(&self, raw: &Value) {
        let Some(page) = script_json(raw) else {
            return;
        };
        let mut state = self.lock();
        if state.start_url.is_empty() {
            state.start_url = text_of(&page[URL_KEY]);
        }
        if let Some(events) = page[EVENTS_KEY].as_array() {
            state.events.extend(events.iter().cloned());
        }
    }

    pub fn push_navigation(&self, url: &str) {
        let event = json!({
            "kind": NAVIGATE_KIND,
            "selectors": [],
            "label": "",
            "value": url,
            URL_KEY: url,
        });
        self.lock().events.push(event);
    }

    pub fn merged_with(&self, raw: &Value) -> Value {
        let state = self.lock();
        let page = script_json(raw);
        if page.is_none() && state.events.is_empty() {
            return raw.clone();
        }
        let page = page.unwrap_or(Value::Null);
        let page_url = text_of(&page[URL_KEY]);
        let start_url = if state.start_url.is_empty() {
            page_url
        } else {
            state.start_url.clone()
        };
        let mut events = state.events.clone();
        if let Some(page_events) = page[EVENTS_KEY].as_array() {
            events.extend(page_events.iter().cloned());
        }
        Value::String(json!({ URL_KEY: start_url, EVENTS_KEY: events }).to_string())
    }

    fn lock(&self) -> MutexGuard<'_, CarriedState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn script_json(raw: &Value) -> Option<Value> {
    let text = raw.as_str().filter(|text| !text.is_empty())?;
    serde_json::from_str(text).ok()
}

fn text_of(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_string()
}
