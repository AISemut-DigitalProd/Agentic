use serde_json::{Value, json};

use super::builder::tool;

pub(super) fn interaction_tools() -> Vec<Value> {
    vec![
        tool(
            "click",
            "Click a DOM element by ref (e.g. e3), CSS selector, or visible text.",
            json!({
                "ref": { "type": "string" },
                "selector": { "type": "string" },
                "text": { "type": "string" }
            }),
            &[],
        ),
        tool(
            "dblclick",
            "Double-click a DOM element (e.g. to enter text edit mode in visual editors).",
            json!({
                "ref": { "type": "string" },
                "selector": { "type": "string" },
                "text": { "type": "string" }
            }),
            &[],
        ),
        tool(
            "click_xy",
            "Click or double-click at viewport coordinates {x, y} (useful for <canvas>).",
            json!({
                "x": { "type": "number" },
                "y": { "type": "number" },
                "double": { "type": "boolean" }
            }),
            &["x", "y"],
        ),
        tool(
            "hover",
            "Hover over a DOM element by ref, selector, or text.",
            json!({
                "ref": { "type": "string" },
                "selector": { "type": "string" },
                "text": { "type": "string" }
            }),
            &[],
        ),
        tool(
            "drag",
            "Drag from a ref or {from_x, from_y} to {to_x, to_y} or to_ref.",
            json!({
                "ref": { "type": "string" },
                "from_x": { "type": "number" },
                "from_y": { "type": "number" },
                "to_x": { "type": "number" },
                "to_y": { "type": "number" },
                "to_ref": { "type": "string" }
            }),
            &[],
        ),
        tool(
            "type",
            "Type text into an input, textarea, contenteditable, or currently active element.",
            json!({
                "ref": { "type": "string" },
                "selector": { "type": "string" },
                "text": { "type": "string" },
                "clear": { "type": "boolean" }
            }),
            &["text"],
        ),
        tool(
            "press",
            "Press a keyboard key (e.g. Enter, Tab, Escape) optionally on a target element.",
            json!({
                "ref": { "type": "string" },
                "key": { "type": "string" }
            }),
            &["key"],
        ),
        tool(
            "shortcut",
            "Send a keyboard shortcut (e.g. Meta+a, Ctrl+c, Delete, or single key like 't').",
            json!({
                "keys": { "type": "string" }
            }),
            &["keys"],
        ),
        tool(
            "select",
            "Select an option in a <select> dropdown by ref/selector and option text/value.",
            json!({
                "ref": { "type": "string" },
                "selector": { "type": "string" },
                "text": { "type": "string" },
                "value": { "type": "string" }
            }),
            &[],
        ),
        tool(
            "check",
            "Toggle or check a checkbox/radio element.",
            json!({
                "ref": { "type": "string" },
                "selector": { "type": "string" }
            }),
            &[],
        ),
        tool(
            "scroll",
            "Scroll the page vertically by dy pixels (positive = down, negative = up).",
            json!({
                "dy": { "type": "number" },
                "dx": { "type": "number" }
            }),
            &["dy"],
        ),
        tool(
            "batch",
            "Run 2-10 fast UI actions (click/type/press/scroll/shortcut) in sequence.",
            json!({
                "steps": { "type": "array", "items": { "type": "object" } },
                "delay_ms": { "type": "integer" }
            }),
            &["steps"],
        ),
    ]
}

pub(super) fn script_tools() -> Vec<Value> {
    vec![tool(
        "eval_js",
        "Execute JavaScript in the active page and return the result.",
        json!({
            "code": { "type": "string" }
        }),
        &["code"],
    )]
}

pub(super) fn page_guard_tools() -> Vec<Value> {
    vec![
        tool(
            "upload_file",
            "Queue a local file path so the next file-upload picker fills automatically without blocking.",
            json!({
                "path": { "type": "string" }
            }),
            &["path"],
        ),
        tool(
            "handle_dialog",
            "Set how the next JS confirm/alert dialog should be answered (accept=true/false).",
            json!({
                "accept": { "type": "boolean" }
            }),
            &["accept"],
        ),
    ]
}
