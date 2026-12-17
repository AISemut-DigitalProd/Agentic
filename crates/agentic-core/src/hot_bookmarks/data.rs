use serde::{Deserialize, Serialize};
use url::Url;

pub const DEFAULT_CATEGORY_ID: &str = "favorites";
pub const MAX_CATEGORY_NAME_CHARS: usize = 48;
pub const MAX_TITLE_CHARS: usize = 96;
const DEFAULT_CATEGORY_NAME: &str = "Favorites";
const FALLBACK_CATEGORY_ID: &str = "category";
const SCHEME_SEPARATOR: &str = "://";
const DEFAULT_SCHEME: &str = "https://";
const FIRST_SUFFIX: u32 = 2;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub url: String,
    #[serde(default)]
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Category {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub items: Vec<Item>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HotBookmarkData {
    #[serde(default)]
    pub categories: Vec<Category>,
}

impl HotBookmarkData {
    pub fn default_library() -> Self {
        Self {
            categories: vec![Category {
                id: DEFAULT_CATEGORY_ID.into(),
                name: DEFAULT_CATEGORY_NAME.into(),
                items: Vec::new(),
            }],
        }
    }

    pub fn add_category(&mut self, name: &str) -> Option<String> {
        let name = name.trim();
        if name.is_empty() {
            return None;
        }
        let id = self.unique_id(name);
        self.categories.push(Category {
            id: id.clone(),
            name: name.chars().take(MAX_CATEGORY_NAME_CHARS).collect(),
            items: Vec::new(),
        });
        Some(id)
    }

    pub fn remove_category(&mut self, id: &str) -> bool {
        let before = self.categories.len();
        self.categories.retain(|category| category.id != id);
        self.categories.len() != before
    }

    pub fn add_item(&mut self, category: &str, url: &str, title: &str) -> bool {
        let Some(url) = normalize_bookmark_url(url) else {
            return false;
        };
        let wanted = category.trim();
        let index = self
            .categories
            .iter()
            .position(|c| {
                !wanted.is_empty() && (c.id == wanted || c.name.eq_ignore_ascii_case(wanted))
            })
            .unwrap_or_default();
        let Some(target) = self.categories.get_mut(index) else {
            return false;
        };
        let title = match title.trim() {
            "" => host_label(&url),
            title => title.chars().take(MAX_TITLE_CHARS).collect(),
        };
        match target.items.iter_mut().find(|item| item.url == url) {
            Some(existing) => existing.title = title,
            None => target.items.push(Item { url, title }),
        }
        true
    }

    pub fn remove_item(&mut self, category: &str, url: &str) -> bool {
        let Some(target) = self.categories.iter_mut().find(|c| c.id == category) else {
            return false;
        };
        let before = target.items.len();
        target.items.retain(|item| item.url != url);
        target.items.len() != before
    }

    fn unique_id(&self, name: &str) -> String {
        let base = match slug(name) {
            slug if slug.is_empty() => FALLBACK_CATEGORY_ID.to_string(),
            slug => slug,
        };
        let taken = |id: &str| self.categories.iter().any(|category| category.id == id);
        if !taken(&base) {
            return base;
        }
        let mut suffix = FIRST_SUFFIX;
        while taken(&format!("{base}-{suffix}")) {
            suffix += 1;
        }
        format!("{base}-{suffix}")
    }
}

pub fn normalize_bookmark_url(raw: &str) -> Option<String> {
    let raw = raw.trim();
    if raw.is_empty() {
        return None;
    }
    let parsed = if raw.contains(SCHEME_SEPARATOR) {
        Url::parse(raw).ok()?
    } else {
        Url::parse(&format!("{DEFAULT_SCHEME}{raw}")).ok()?
    };
    matches!(parsed.scheme(), "http" | "https").then(|| parsed.to_string())
}

fn host_label(url: &str) -> String {
    Url::parse(url)
        .ok()
        .and_then(|parsed| parsed.host_str().map(str::to_string))
        .unwrap_or_else(|| url.to_string())
}

fn slug(name: &str) -> String {
    let mut out: String = name
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    while out.contains("--") {
        out = out.replace("--", "-");
    }
    out.trim_matches('-').to_string()
}
