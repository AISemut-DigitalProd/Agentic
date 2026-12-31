use super::*;
use crate::prompt::{base_prompt, base_prompt_for_model};

const APP_ONLY_TOOLS: [&str; 4] = ["open_tab", "navigate", "click", "fill"];

#[test]
fn headless_prompt_omits_browser_actions() {
    let prompt = headless_prompt_for_model("");
    for tool in BROWSER_HOST_TOOLS {
        assert!(!prompt.contains(&format!("`{tool}`")), "{tool}");
    }
    assert!(!prompt.contains("active tab"));
}

#[test]
fn headless_prompt_requires_extracting_given_pages() {
    let prompt = headless_prompt_for_model("");
    assert!(prompt.contains("must come from `web_extract(url)`"));
    assert!(prompt.contains("`web_search(query)`"));
    assert!(prompt.ends_with(HEADLESS_PROMPT));
}

#[test]
fn app_prompt_keeps_browser_actions() {
    let prompt = base_prompt();
    assert!(prompt.contains("`open_tab`"));
    assert!(prompt.contains("`batch`"));
    assert!(!prompt.contains(HEADLESS_PROMPT));
    assert_eq!(prompt, base_prompt_for_model(""));
    for tool in APP_ONLY_TOOLS {
        assert!(prompt.contains(tool), "{tool}");
    }
}
