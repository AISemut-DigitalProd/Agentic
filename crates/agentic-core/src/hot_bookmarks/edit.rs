use serde_json::Value;

use super::data::HotBookmarkData;
use super::store::{HotBookmarks, URL_REJECTED};

pub const CATEGORY_NAME_REJECTED: &str = "Hot Bookmark: category name is empty.";
pub const CATEGORY_NOT_FOUND: &str = "Hot Bookmark: category not found.";
pub const ITEM_NOT_FOUND: &str = "Hot Bookmark: bookmark not found.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BookmarkEdit {
    Read,
    AddCategory {
        name: String,
    },
    RemoveCategory {
        id: String,
    },
    AddItem {
        category: String,
        url: String,
        title: String,
    },
    RemoveItem {
        category: String,
        url: String,
    },
}

fn text(payload: &Value, key: &str) -> String {
    payload[key].as_str().unwrap_or_default().to_string()
}

impl BookmarkEdit {
    pub fn parse(op: &str, payload: &Value) -> Option<Self> {
        let edit = match op {
            "hbGet" => Self::Read,
            "hbAddCategory" => Self::AddCategory {
                name: text(payload, "name"),
            },
            "hbDelCategory" => Self::RemoveCategory {
                id: text(payload, "id"),
            },
            "hbAddItem" => Self::AddItem {
                category: text(payload, "category"),
                url: text(payload, "url"),
                title: text(payload, "title"),
            },
            "hbDelItem" => Self::RemoveItem {
                category: text(payload, "category"),
                url: text(payload, "url"),
            },
            _ => return None,
        };
        Some(edit)
    }

    fn apply_to(&self, data: &mut HotBookmarkData) -> Result<bool, &'static str> {
        let changed = match self {
            Self::Read => return Ok(false),
            Self::AddCategory { name } => data.add_category(name).is_some(),
            Self::RemoveCategory { id } => data.remove_category(id),
            Self::AddItem {
                category,
                url,
                title,
            } => data.add_item(category, url, title),
            Self::RemoveItem { category, url } => data.remove_item(category, url),
        };
        if changed {
            return Ok(true);
        }
        Err(self.failure())
    }

    fn failure(&self) -> &'static str {
        match self {
            Self::AddCategory { .. } => CATEGORY_NAME_REJECTED,
            Self::RemoveCategory { .. } => CATEGORY_NOT_FOUND,
            Self::AddItem { .. } => URL_REJECTED,
            Self::Read | Self::RemoveItem { .. } => ITEM_NOT_FOUND,
        }
    }
}

impl HotBookmarks {
    pub fn apply(&self, edit: &BookmarkEdit) -> (HotBookmarkData, Result<(), String>) {
        let mut data = self.load();
        let outcome = match edit.apply_to(&mut data) {
            Ok(true) => self.save(&data),
            Ok(false) => Ok(()),
            Err(reason) => Err(reason.to_string()),
        };
        (data, outcome)
    }
}
