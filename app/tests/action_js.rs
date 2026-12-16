use app::bridge::{ACTION_TPL, JS_ACTIONS, action_js};
use serde_json::json;

#[test]
fn action_js_injects_normalized_mode_and_payload() {
    let action = json!({"action": "click", "selector": "#go"});
    let cases = [
        ("always", "always"),
        ("OFF", "off"),
        ("on_action", "on_action"),
        ("bogus", "on_action"),
    ];
    for (mode, expected) in cases {
        let js = action_js(&action, mode);
        assert!(js.contains(&format!("var pointerMode = '{expected}';")));
        assert!(js.contains("prefers-reduced-motion: reduce"));
        assert!(js.contains("\"#go\""));
        assert!(!js.contains("__ACTION__") && !js.contains("__POINTER_MODE__"));
    }
}

#[test]
fn template_keeps_mochi_pointer_tokens() {
    let tokens = [
        "#22d3ee",
        "pointer(cx, cy, true)",
        "pointer(hx, hy, false)",
        "pointerOn(el, false)",
        "pointer(x1, y1, false)",
        "pointer(x2, y2, true)",
        "pointer-events:none",
        "Mochi",
        "__agentic_pointer_host",
        "data-agentic-ref",
    ];
    for token in tokens {
        assert!(ACTION_TPL.contains(token), "missing {token}");
    }
    assert!(!ACTION_TPL.to_lowercase().contains("slancar"));
}

#[test]
fn every_js_action_has_a_handler_in_the_template() {
    for name in JS_ACTIONS {
        assert!(
            ACTION_TPL.contains(&format!("'{name}'")),
            "no handler for {name}"
        );
    }
}
