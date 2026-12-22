use serde_json::Value;

pub const MAX_SELECTORS: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SelectorKind {
    Id,
    Name,
    AriaLabel,
    TestId,
    RoleText,
    Css,
}

impl SelectorKind {
    pub fn parse(label: &str) -> Option<Self> {
        match label.trim() {
            "id" => Some(Self::Id),
            "name" => Some(Self::Name),
            "aria-label" => Some(Self::AriaLabel),
            "data-testid" => Some(Self::TestId),
            "role-text" => Some(Self::RoleText),
            "css" => Some(Self::Css),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::Name => "name",
            Self::AriaLabel => "aria-label",
            Self::TestId => "data-testid",
            Self::RoleText => "role-text",
            Self::Css => "css",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selector {
    pub kind: SelectorKind,
    pub value: String,
}

impl Selector {
    pub fn from_json(value: &Value) -> Option<Self> {
        let kind = SelectorKind::parse(value["kind"].as_str()?)?;
        let text = value["value"].as_str()?.trim();
        (!text.is_empty()).then(|| Self {
            kind,
            value: text.to_string(),
        })
    }

    pub fn describe(&self) -> String {
        format!("{}={}", self.kind.label(), self.value)
    }
}

pub fn rank_selectors(mut selectors: Vec<Selector>) -> Vec<Selector> {
    selectors.sort_by_key(|selector| selector.kind);
    selectors.dedup();
    selectors.truncate(MAX_SELECTORS);
    selectors
}
