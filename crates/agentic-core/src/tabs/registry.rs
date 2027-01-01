use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

const FIRST_TAB_ID: u64 = 1;
const MAX_CUSTOM_TITLE_CHARS: usize = 80;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tab {
    pub id: u64,
    pub url: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_title: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabRegistry {
    tabs: Vec<Tab>,
    active: Option<u64>,
    next_id: u64,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Session {
    tabs: Vec<Tab>,
    active: Option<u64>,
    next_id: u64,
}

impl Default for TabRegistry {
    fn default() -> Self {
        Self {
            tabs: Vec::new(),
            active: None,
            next_id: FIRST_TAB_ID,
        }
    }
}

impl TabRegistry {
    pub fn open(&mut self, url: &str, title: &str) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.tabs.push(Tab {
            id,
            url: url.to_string(),
            title: title.to_string(),
            custom_title: None,
        });
        self.active = Some(id);
        id
    }

    pub fn select(&mut self, id: u64) -> bool {
        let known = self.contains(id);
        if known {
            self.active = Some(id);
        }
        known
    }

    pub fn close(&mut self, id: u64) {
        let Some(pos) = self.tabs.iter().position(|t| t.id == id) else {
            return;
        };
        self.tabs.remove(pos);
        if self.active == Some(id) {
            self.active = self
                .tabs
                .get(pos.saturating_sub(1))
                .or_else(|| self.tabs.first())
                .map(|t| t.id);
        }
    }

    pub fn update(&mut self, id: u64, url: Option<&str>, title: Option<&str>) {
        let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) else {
            return;
        };
        if let Some(url) = url {
            tab.url = url.to_string();
        }
        if let Some(title) = title {
            tab.title = title.to_string();
        }
    }

    pub fn rename(&mut self, id: u64, custom_title: Option<&str>) -> bool {
        let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) else {
            return false;
        };
        let next = custom_title
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| s.chars().take(MAX_CUSTOM_TITLE_CHARS).collect::<String>());
        if tab.custom_title == next {
            return false;
        }
        tab.custom_title = next;
        true
    }

    pub fn active(&self) -> Option<&Tab> {
        let id = self.active?;
        self.tabs.iter().find(|t| t.id == id)
    }

    pub fn tabs(&self) -> &[Tab] {
        &self.tabs
    }

    pub fn to_session(&self) -> Value {
        json!({"tabs": self.tabs, "active": self.active, "next_id": self.next_id})
    }

    pub fn from_session(value: &Value) -> Self {
        let session: Session = serde_json::from_value(value.clone()).unwrap_or_default();
        let highest = session.tabs.iter().map(|t| t.id).max().unwrap_or(0);
        let mut registry = Self {
            next_id: session.next_id.max(highest + 1).max(FIRST_TAB_ID),
            tabs: session.tabs,
            active: None,
        };
        registry.active = session.active.filter(|id| registry.contains(*id));
        if registry.active.is_none() {
            registry.active = registry.tabs.first().map(|t| t.id);
        }
        registry
    }

    fn contains(&self, id: u64) -> bool {
        self.tabs.iter().any(|t| t.id == id)
    }
}
