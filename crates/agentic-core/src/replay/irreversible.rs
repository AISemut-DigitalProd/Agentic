use serde_json::Value;

use super::types::{IrreversibleAction, StepRecord, action_name};

const IRREVERSIBLE_ACTIONS: [(&str, &str); 7] = [
    ("submit", "A form was submitted"),
    ("submit_form", "A form was submitted"),
    ("send_message", "A message was sent"),
    ("pay", "A payment was made"),
    ("purchase", "A purchase was made"),
    ("publish", "Content was published"),
    (
        "navigate",
        "The page was left and unsaved input there may be lost",
    ),
];
const CLICK_ACTIONS: [&str; 2] = ["click", "press"];
const LABEL_KEYS: [&str; 4] = ["label", "text", "name_hint", "target"];
const IRREVERSIBLE_LABELS: [(&str, &str); 8] = [
    ("send", "A message may have been sent"),
    ("pay", "A payment may have been made"),
    ("buy", "A purchase may have been made"),
    ("place order", "An order may have been placed"),
    ("checkout", "A purchase may have been made"),
    ("submit", "A form may have been submitted"),
    ("publish", "Content may have been published"),
    ("post", "Content may have been posted"),
];

pub fn classify_irreversible(action: &Value) -> Option<String> {
    let name = action_name(action).to_lowercase();
    if let Some((_, reason)) = IRREVERSIBLE_ACTIONS
        .iter()
        .find(|(known, _)| *known == name)
    {
        return Some((*reason).to_string());
    }
    if !CLICK_ACTIONS.contains(&name.as_str()) {
        return None;
    }
    let label = normalized_label(action);
    IRREVERSIBLE_LABELS
        .iter()
        .find(|(word, _)| label.contains(&format!(" {word} ")))
        .map(|(_, reason)| (*reason).to_string())
}

pub fn irreversible_steps(steps: &[StepRecord], from_step: u32) -> Vec<IrreversibleAction> {
    steps
        .iter()
        .filter(|step| step.index >= from_step)
        .filter_map(StepRecord::irreversible_action)
        .collect()
}

fn normalized_label(action: &Value) -> String {
    let joined = LABEL_KEYS
        .iter()
        .filter_map(|key| action[*key].as_str())
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    let spaced: String = joined
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    format!(
        " {} ",
        spaced.split_whitespace().collect::<Vec<_>>().join(" ")
    )
}
