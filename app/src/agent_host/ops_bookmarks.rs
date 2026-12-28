use agentic_core::hot_bookmarks::{
    BookmarkEdit, HotBookmarkData, HotBookmarks, normalize_bookmark_url,
};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::bookmark_errors::localize_bookmark_error;
use super::panel_ui::{emit, emit_log};
use crate::state::AppState;
use crate::tabs::open_tab;

const HOT_BOOKMARKS_EVENT: &str = "hbSet";
const OPEN_MANAGER_EVENT: &str = "hbOpen";
const ERROR_EVENT: &str = "hbError";
const OPEN_URL_OP: &str = "hbOpenUrl";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    if op == OPEN_URL_OP {
        open_bookmark(app, payload);
        return true;
    }
    let Some(edit) = BookmarkEdit::parse(op, payload) else {
        return false;
    };
    apply_edit(app, &edit);
    true
}

pub fn apply_edit(app: &AppHandle, edit: &BookmarkEdit) {
    let (data, outcome) = hot_bookmarks(app).apply(edit);
    emit(app, HOT_BOOKMARKS_EVENT, data);
    if let Err(error) = outcome {
        emit(
            app,
            ERROR_EVENT,
            json!({"message": localize_bookmark_error(error)}),
        );
    }
}

pub fn show_manager(app: &AppHandle) {
    emit(app, OPEN_MANAGER_EVENT, json!({}));
    apply_edit(app, &BookmarkEdit::Read);
}

pub fn categories(app: &AppHandle) -> HotBookmarkData {
    hot_bookmarks(app).load()
}

fn hot_bookmarks(app: &AppHandle) -> HotBookmarks {
    HotBookmarks::at(app.state::<AppState>().paths.hot_bookmarks_file())
}

fn open_bookmark(app: &AppHandle, payload: &Value) {
    let Some(url) = payload["url"].as_str().and_then(normalize_bookmark_url) else {
        return;
    };
    if let Err(error) = open_tab(app, &url) {
        emit_log(app, &format!("⚠ {error}"));
    }
}
