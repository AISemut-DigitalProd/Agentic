pub const MAX_MENTION_TABS: usize = 8;
const ALL_TOKEN: &str = "@all";
const TAB_TOKEN: &str = "@tab";
const TAB_EQUALS_PREFIX: &str = "@tab=";
const GROUP_PREFIX: &str = "@group:";
const REFERENCED_HEADER: &str = "\n\nReferenced tabs (@mention):\n";

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Mention {
    Active,
    All,
    Tab(usize),
    Group(String),
}

pub fn parse_mentions(prompt: &str) -> (String, Mention) {
    let mut cleaned: Vec<String> = Vec::new();
    let mut mention = Mention::Active;
    let tokens: Vec<&str> = prompt.split_whitespace().collect();
    let mut i = 0;
    while i < tokens.len() {
        let token = tokens[i];
        if token == ALL_TOKEN {
            mention = Mention::All;
        } else if token == TAB_TOKEN {
            if let Some(n) = tokens.get(i + 1).and_then(|t| t.parse::<usize>().ok()) {
                mention = Mention::Tab(n);
                i += 1;
            }
        } else if let Some(rest) = token.strip_prefix(TAB_EQUALS_PREFIX) {
            if let Ok(n) = rest.parse::<usize>() {
                mention = Mention::Tab(n);
            }
        } else if let Some(name) = token.strip_prefix(GROUP_PREFIX) {
            mention = Mention::Group(name.to_string());
        } else {
            cleaned.push(token.to_string());
        }
        i += 1;
    }
    (cleaned.join(" "), mention)
}

pub fn referenced_tabs(mention: &Mention, tab_count: usize) -> Vec<usize> {
    match mention {
        Mention::Tab(n) if (1..=tab_count).contains(n) => vec![n - 1],
        Mention::All => (0..tab_count).take(MAX_MENTION_TABS).collect(),
        _ => Vec::new(),
    }
}

pub fn referenced_list(indices: &[usize], tabs: &[(String, String)]) -> String {
    let lines: Vec<String> = indices
        .iter()
        .filter_map(|&i| tabs.get(i).map(|(title, url)| (i, title, url)))
        .map(|(i, title, url)| format!("[t{}] {title} <{url}>", i + 1))
        .collect();
    if lines.is_empty() {
        return String::new();
    }
    format!("{REFERENCED_HEADER}{}", lines.join("\n"))
}
