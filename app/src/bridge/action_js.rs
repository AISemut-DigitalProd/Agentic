use agentic_core::settings::normalize_pointer_mode;
use serde_json::Value;

pub const ACTION_TPL: &str = concat!(
    "(function(root){",
    include_str!("../../assets/js/actions/pick.js"),
    include_str!("../../assets/js/actions/pointer.js"),
    include_str!("../../assets/js/actions/surface.js"),
    include_str!("../../assets/js/actions/mouse.js"),
    include_str!("../../assets/js/actions/set_value.js"),
    include_str!("../../assets/js/actions/shortcut.js"),
    include_str!("../../assets/js/actions/run_page.js"),
    include_str!("../../assets/js/actions/run_input.js"),
    include_str!("../../assets/js/actions/run_parity.js"),
    include_str!("../../assets/js/actions/run_element.js"),
    include_str!("../../assets/js/actions/batch.js"),
    include_str!("../../assets/js/actions/main.js"),
    "})(__ACTION__)"
);

pub const JS_ACTIONS: [&str; 15] = [
    "click", "dblclick", "click_xy", "hover", "drag", "type", "scroll", "press", "shortcut",
    "select", "check", "batch", "eval_js", "fill_form", "draw",
];

const POINTER_MODE_TOKEN: &str = "__POINTER_MODE__";
const ACTION_TOKEN: &str = "__ACTION__";

pub fn action_js(action: &Value, pointer_mode: &str) -> String {
    ACTION_TPL
        .replace(POINTER_MODE_TOKEN, normalize_pointer_mode(pointer_mode))
        .replace(ACTION_TOKEN, &action.to_string())
}
