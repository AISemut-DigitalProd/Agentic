const STATE_CHANGING_ACTIONS: [&str; 16] = [
    "navigate",
    "open_tab",
    "close_tab",
    "export_pdf",
    "export_image",
    "click",
    "dblclick",
    "click_xy",
    "drag",
    "type",
    "press",
    "shortcut",
    "select",
    "check",
    "batch",
    "eval_js",
];

pub fn changes_page_state(name: &str) -> bool {
    STATE_CHANGING_ACTIONS.contains(&name)
}
