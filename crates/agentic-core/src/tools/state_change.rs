const STATE_CHANGING_ACTIONS: [&str; 18] = [
    "navigate",
    "open_tab",
    "close_tab",
    "export_pdf",
    "export_image",
    "click",
    "dblclick",
    "click_xy",
    "click_mark",
    "type_mark",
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
