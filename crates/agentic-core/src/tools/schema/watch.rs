use serde_json::{Value, json};

use super::builder::tool;

pub(super) fn watch_tools() -> Vec<Value> {
    vec![tool(
        "watch_page",
        "Watch a web page element on a schedule and notify the user when a condition is met. op=add (default) needs url, a CSS selector or an element mark number, and a condition in plain Indonesian or English (e.g. \"harga di bawah 500000\", \"teks berubah\", \"mengandung stok tersedia\", \"price above 100\"). op=list shows active watches. op=stop needs id. Light fetch first, browser fallback for pages that need JavaScript or login.",
        json!({
            "op": { "type": "string", "enum": ["add", "list", "stop"] },
            "url": { "type": "string" },
            "selector": { "type": "string", "description": "CSS selector: #id, .class, tag, tag.class or [attr=\"value\"]" },
            "mark": { "type": "integer", "description": "Element mark number from mark_elements" },
            "condition": { "type": "string" },
            "interval_secs": { "type": "integer", "description": "Seconds between checks; minimum 60, default 900" },
            "id": { "type": "string", "description": "Watch id for op=stop" }
        }),
        &[],
    )]
}
