use serde_json::{Value, json};

use super::builder::tool;

pub(super) fn bookmark_tools() -> Vec<Value> {
    vec![
        tool(
            "hot_bookmark_add",
            "Save a page to Hot Bookmark under a category (defaults to the first category).",
            json!({
                "url": { "type": "string", "description": "Page URL; omit for the active tab" },
                "category": { "type": "string", "description": "Category id or name" },
                "title": { "type": "string" }
            }),
            &[],
        ),
        tool(
            "hot_bookmark_categories",
            "List Hot Bookmark categories and their saved pages.",
            json!({}),
            &[],
        ),
    ]
}

pub(super) fn navigation_tools() -> Vec<Value> {
    vec![
        tool(
            "navigate",
            "Navigate the active tab to a URL.",
            json!({
                "url": { "type": "string" }
            }),
            &["url"],
        ),
        tool(
            "back",
            "Go back one page in browser history.",
            json!({}),
            &[],
        ),
        tool(
            "open_tab",
            "Open a URL in a new browser tab and make it the active tab. Do not call list_tabs/switch_tab afterwards unless you open additional tabs.",
            json!({
                "url": { "type": "string" }
            }),
            &["url"],
        ),
        tool(
            "switch_tab",
            "Switch active tab by the 1-based index shown by list_tabs as [tN] (only needed when several tabs already exist).",
            json!({
                "index": { "type": "integer" }
            }),
            &["index"],
        ),
        tool(
            "close_tab",
            "Close a tab by the 1-based index shown by list_tabs as [tN].",
            json!({
                "index": { "type": "integer" }
            }),
            &["index"],
        ),
        tool(
            "list_tabs",
            "List all open browser tabs with their index, title, and URL.",
            json!({}),
            &[],
        ),
        tool(
            "wait_for",
            "Wait for a given number of milliseconds.",
            json!({
                "ms": { "type": "integer" }
            }),
            &["ms"],
        ),
        tool(
            "wait_selector",
            "Wait until a CSS selector appears on the page.",
            json!({
                "selector": { "type": "string" },
                "ms": { "type": "integer" }
            }),
            &["selector"],
        ),
        tool(
            "assert",
            "Verify that specific text appears on the current page.",
            json!({
                "text": { "type": "string" }
            }),
            &["text"],
        ),
    ]
}
