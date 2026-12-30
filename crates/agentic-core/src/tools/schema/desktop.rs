use serde_json::{Value, json};

use super::builder::tool;

pub(super) fn desktop_tools() -> Vec<Value> {
    vec![
        tool(
            "screen_text",
            "Read on-screen text and its coordinates with OCR (tesseract), plus the focused app and cursor position.",
            json!({}),
            &[],
        ),
        tool(
            "desktop_move",
            "Move the desktop mouse cursor to screen coordinates {x, y}.",
            json!({
                "x": { "type": "number" },
                "y": { "type": "number" }
            }),
            &["x", "y"],
        ),
        tool(
            "desktop_click",
            "Click at desktop screen coordinates {x, y}.",
            json!({
                "x": { "type": "number" },
                "y": { "type": "number" },
                "double": { "type": "boolean" }
            }),
            &["x", "y"],
        ),
        tool(
            "desktop_type",
            "Type Unicode text into the focused desktop application. Uses the clipboard paste path; set restore_clipboard=false to keep the text on the clipboard.",
            json!({
                "text": { "type": "string" },
                "restore_clipboard": { "type": "boolean" }
            }),
            &["text"],
        ),
        tool(
            "desktop_key",
            "Press one key system-wide, optionally with modifiers. Keys: letters, digits, return, tab, space, esc, arrows, home, end, pageup, pagedown, forwarddelete, delete, f1..f12. Mods: cmd, shift, alt, ctrl.",
            json!({
                "key": { "type": "string" },
                "mods": { "type": "array", "items": { "type": "string" } }
            }),
            &["key"],
        ),
        tool(
            "desktop_scroll",
            "Scroll the window under the cursor. Positive dy scrolls up, negative scrolls down.",
            json!({
                "dy": { "type": "integer", "minimum": -50, "maximum": 50 }
            }),
            &["dy"],
        ),
        tool(
            "desktop_focus",
            "Bring a running desktop app to the front by name or desktop entry id, so later typing and shortcuts land in it.",
            json!({
                "app": { "type": "string" }
            }),
            &["app"],
        ),
    ]
}

pub(super) fn desktop_mark_tools() -> Vec<Value> {
    vec![
        tool(
            "desktop_snapshot",
            "Number the interactive elements of the focused Linux desktop window (AT-SPI accessibility tree, falling back to OCR and screen regions). Returns a snapshot id and numbered marks; use them with desktop_click_mark and desktop_type_mark. Any other desktop action makes the marks stale, so snapshot again afterwards.",
            json!({}),
            &[],
        ),
        tool(
            "desktop_click_mark",
            "Click a numbered mark from the latest desktop_snapshot. Pass the snapshot id shown with the list.",
            json!({
                "mark": { "type": "integer" },
                "snapshot": { "type": "integer" },
                "double": { "type": "boolean" }
            }),
            &["mark"],
        ),
        tool(
            "desktop_type_mark",
            "Click a numbered mark from the latest desktop_snapshot, then paste text into it. Pass the snapshot id shown with the list.",
            json!({
                "mark": { "type": "integer" },
                "snapshot": { "type": "integer" },
                "text": { "type": "string" }
            }),
            &["mark", "text"],
        ),
    ]
}
