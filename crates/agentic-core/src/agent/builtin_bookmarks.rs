use serde_json::Value;

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::hot_bookmarks::HotBookmarks;

pub const BOOKMARKS_UNAVAILABLE: &str = "Hot Bookmark storage is not configured.";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn with_hot_bookmarks(mut self, bookmarks: HotBookmarks) -> Self {
        self.hot_bookmarks = Some(bookmarks);
        self
    }

    pub(super) fn hot_bookmark_add(&mut self, action: &Value) -> ActionOutcome {
        let url = action["url"]
            .as_str()
            .map(str::trim)
            .filter(|url| !url.is_empty())
            .map(str::to_string)
            .or_else(|| self.executor.page_view().map(|view| view.url))
            .unwrap_or_default();
        let category = action["category"].as_str().unwrap_or_default();
        let title = action["title"].as_str().unwrap_or_default();
        let line = match self.hot_bookmarks.as_ref() {
            Some(bookmarks) => bookmarks
                .add(category, &url, title)
                .unwrap_or_else(|error| error),
            None => BOOKMARKS_UNAVAILABLE.to_string(),
        };
        self.logged(line)
    }

    pub(super) fn hot_bookmark_categories(&mut self) -> ActionOutcome {
        let line = self
            .hot_bookmarks
            .as_ref()
            .map(HotBookmarks::categories_summary)
            .unwrap_or_else(|| BOOKMARKS_UNAVAILABLE.to_string());
        self.logged(line)
    }

    fn logged(&self, line: String) -> ActionOutcome {
        self.ui.log(&line);
        ActionOutcome::Continue { observation: line }
    }
}
