use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Risk {
    Read,
    Write,
    External,
}

impl Risk {
    pub fn label(self) -> &'static str {
        match self {
            Risk::Read => "read",
            Risk::Write => "write",
            Risk::External => "external",
        }
    }
}

const READ_PAGE_ACTIONS: [&str; 3] = ["scroll", "hover", "wait_selector"];
const EXTERNAL_PAGE_ACTIONS: [&str; 2] = ["batch", "eval_js"];
const DESTRUCTIVE_WORDS: [&str; 9] = [
    "pay",
    "buy",
    "delete",
    "hapus",
    "kirim",
    "submit",
    "checkout",
    "unsubscribe",
    "transfer",
];
const DESTRUCTIVE_FIELDS: [&str; 3] = ["text", "selector", "ref"];

pub fn page_action_risk(name: &str, action: &Value) -> Risk {
    if READ_PAGE_ACTIONS.contains(&name) {
        Risk::Read
    } else if EXTERNAL_PAGE_ACTIONS.contains(&name) || is_destructive(action) {
        Risk::External
    } else {
        Risk::Write
    }
}

pub fn is_destructive(action: &Value) -> bool {
    let haystack = DESTRUCTIVE_FIELDS
        .iter()
        .map(|field| action[*field].as_str().unwrap_or_default())
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase();
    DESTRUCTIVE_WORDS.iter().any(|word| haystack.contains(word))
}
