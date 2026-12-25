use serde_json::Value;

use super::redact::redact_value;
use super::selector::{Selector, rank_selectors};

pub const MAX_RECORDED_EVENTS: usize = 200;
const NO_EVENTS: &str = "Rekaman tidak berisi langkah";
const NO_USABLE_EVENTS: &str = "Rekaman belum berisi langkah yang bisa dipelajari. Klik atau ketik sesuatu di halaman sebelum berhenti merekam.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind {
    Click,
    Type,
    Select,
    Navigate,
    Upload,
}

impl EventKind {
    pub fn parse(label: &str) -> Option<Self> {
        match label.trim() {
            "click" => Some(Self::Click),
            "type" => Some(Self::Type),
            "select" => Some(Self::Select),
            "navigate" => Some(Self::Navigate),
            "upload" => Some(Self::Upload),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Click => "click",
            Self::Type => "type",
            Self::Select => "select",
            Self::Navigate => "navigate",
            Self::Upload => "upload",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedEvent {
    pub kind: EventKind,
    pub selectors: Vec<Selector>,
    pub value: String,
    pub label: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Recording {
    pub start_url: String,
    pub events: Vec<RecordedEvent>,
}

impl Recording {
    pub fn from_json(raw: &Value) -> Result<Self, String> {
        let list = raw["events"].as_array().ok_or(NO_EVENTS)?;
        let events: Vec<RecordedEvent> = list
            .iter()
            .filter_map(RecordedEvent::from_json)
            .take(MAX_RECORDED_EVENTS)
            .collect();
        if events.is_empty() {
            return Err(NO_USABLE_EVENTS.into());
        }
        Ok(Self {
            start_url: text(&raw["url"]),
            events,
        })
    }
}

impl RecordedEvent {
    fn from_json(raw: &Value) -> Option<Self> {
        let kind = EventKind::parse(raw["kind"].as_str()?)?;
        let selectors = raw["selectors"]
            .as_array()
            .map(|list| list.iter().filter_map(Selector::from_json).collect())
            .unwrap_or_default();
        let sensitive = raw["sensitive"].as_bool().unwrap_or(false);
        let value = redact_value(&text(&raw["fieldType"]), sensitive, &text(&raw["value"]));
        Some(Self {
            kind,
            selectors: rank_selectors(selectors),
            value: upload_name(kind, value),
            label: text(&raw["label"]),
            url: text(&raw["url"]),
        })
    }
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().trim().to_string()
}

fn upload_name(kind: EventKind, value: String) -> String {
    if kind != EventKind::Upload {
        return value;
    }
    value
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or_default()
        .to_string()
}
