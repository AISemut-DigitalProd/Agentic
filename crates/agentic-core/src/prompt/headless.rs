use super::system::{SECTION_GAP, prompt_sections};
use crate::tools::BROWSER_HOST_TOOLS;

pub const HEADLESS_PROMPT: &str = include_str!("../../assets/prompts/headless.md");

const BROWSER_PHRASES: [&str; 3] = ["active tab", "open tab", "Page context"];

pub fn headless_prompt_for_model(model_id: &str) -> String {
    let mut sections: Vec<String> = prompt_sections(model_id)
        .into_iter()
        .map(without_browser_lines)
        .collect();
    sections.push(HEADLESS_PROMPT.to_string());
    sections.join(SECTION_GAP)
}

fn without_browser_lines(section: &str) -> String {
    section
        .lines()
        .filter(|line| !mentions_browser(line))
        .collect::<Vec<_>>()
        .join("\n")
}

fn mentions_browser(line: &str) -> bool {
    BROWSER_PHRASES.iter().any(|phrase| line.contains(phrase))
        || BROWSER_HOST_TOOLS
            .iter()
            .any(|tool| line.contains(&format!("`{tool}`")))
}

#[cfg(test)]
#[path = "headless_tests.rs"]
mod tests;
