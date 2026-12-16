use serde_json::{Value, json};

const HEADER_RESERVE: usize = 80;
const TAB_SEPARATOR: &str = "\n\n";

pub struct TabCtx {
    pub index: usize,
    pub title: String,
    pub url: String,
    pub text: String,
}

pub fn merge(tabs: &[TabCtx], budget_chars: usize) -> (String, Vec<Value>) {
    let mut out = String::new();
    let mut cites = Vec::new();
    for tab in tabs {
        let header = format!("[t{}] {} <{}>\n", tab.index + 1, tab.title, tab.url);
        if out.len() + header.len() + HEADER_RESERVE > budget_chars {
            break;
        }
        let remain = budget_chars - out.len() - header.len();
        let take = remain.min(tab.text.len());
        out.push_str(&header);
        out.push_str(&tab.text.chars().take(take).collect::<String>());
        out.push_str(TAB_SEPARATOR);
        cites.push(json!({
            "n": tab.index + 1,
            "title": tab.title,
            "url": tab.url
        }));
    }
    (out.trim_end().to_string(), cites)
}
