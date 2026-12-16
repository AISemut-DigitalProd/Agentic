use serde_json::{Value, json};

use super::builder::tool;

pub(super) fn web_tools() -> Vec<Value> {
    vec![
        tool(
            "web_search",
            "Search the web without navigating the active browser tab.",
            json!({
                "query": { "type": "string" },
                "limit": { "type": "integer" }
            }),
            &["query"],
        ),
        tool(
            "web_extract",
            "Fetch and extract readable text from a URL without opening a tab.",
            json!({
                "url": { "type": "string" }
            }),
            &["url"],
        ),
        tool(
            "background_browse",
            "Legacy alias of web_extract: fetch and extract readable text over plain HTTP (no hidden WebView, no logged-in cookies).",
            json!({
                "url": { "type": "string" }
            }),
            &["url"],
        ),
    ]
}
