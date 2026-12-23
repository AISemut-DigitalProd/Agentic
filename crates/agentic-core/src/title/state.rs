use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TitleSource {
    Derived,
    Llm,
    User,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TitleState {
    title: Option<String>,
    source: Option<TitleSource>,
}

impl TitleState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn restore(title: String, source: TitleSource) -> Self {
        Self {
            title: Some(title),
            source: Some(source),
        }
    }

    pub fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }

    pub fn source(&self) -> Option<TitleSource> {
        self.source
    }

    pub fn offer(&mut self, title: &str, source: TitleSource) -> bool {
        let trimmed = title.trim();
        if trimmed.is_empty() {
            return false;
        }
        if self.source.is_some_and(|current| current > source) {
            return false;
        }
        if self.source == Some(source) && source != TitleSource::User && self.title.is_some() {
            return false;
        }
        self.title = Some(trimmed.to_string());
        self.source = Some(source);
        true
    }

    pub fn awaits_upgrade(&self) -> bool {
        matches!(self.source, None | Some(TitleSource::Derived))
    }
}
