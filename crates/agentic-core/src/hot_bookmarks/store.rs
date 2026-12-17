use std::fs;
use std::path::PathBuf;

use super::data::HotBookmarkData;
use crate::settings::write_private;

pub const NO_CATEGORIES: &str = "Hot Bookmark: no categories";
pub const URL_REJECTED: &str = "Hot Bookmark: URL rejected (need http/https).";

#[derive(Debug, Clone)]
pub struct HotBookmarks {
    path: PathBuf,
}

impl HotBookmarks {
    pub fn at(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn load(&self) -> HotBookmarkData {
        let raw = fs::read_to_string(&self.path).unwrap_or_default();
        if raw.trim().is_empty() {
            return HotBookmarkData::default_library();
        }
        serde_json::from_str(&raw).unwrap_or_else(|_| HotBookmarkData::default_library())
    }

    pub fn save(&self, data: &HotBookmarkData) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        let json = serde_json::to_string_pretty(data).map_err(|error| error.to_string())?;
        write_private(&self.path, &json).map_err(|error| error.to_string())
    }

    pub fn add(&self, category: &str, url: &str, title: &str) -> Result<String, String> {
        let mut data = self.load();
        if !data.add_item(category, url, title) {
            return Err(URL_REJECTED.into());
        }
        self.save(&data)?;
        Ok(format!("🔥 Hot Bookmark: saved {url}"))
    }

    pub fn categories_summary(&self) -> String {
        let summary: Vec<String> = self
            .load()
            .categories
            .iter()
            .map(|category| {
                format!(
                    "{} ({}): {}",
                    category.name,
                    category.items.len(),
                    category.id
                )
            })
            .collect();
        if summary.is_empty() {
            return NO_CATEGORIES.to_string();
        }
        format!("Hot Bookmark categories:\n{}", summary.join("\n"))
    }
}
