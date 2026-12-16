use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Risk {
    Read,
    Write,
    External,
}

const READ_PAGE_ACTIONS: [&str; 3] = ["scroll", "hover", "wait_selector"];
const EXTERNAL_PAGE_ACTIONS: [&str; 2] = ["batch", "eval_js"];

pub fn page_action_risk(name: &str, action: &Value) -> Risk {
    if READ_PAGE_ACTIONS.contains(&name) {
        Risk::Read
    } else if EXTERNAL_PAGE_ACTIONS.contains(&name) || is_destructive(action) {
        Risk::External
    } else {
        Risk::Write
    }
}

fn is_destructive(_action: &Value) -> bool {
    false
}
