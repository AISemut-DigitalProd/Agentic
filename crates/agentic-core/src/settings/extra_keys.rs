use super::agent_settings::AgentSettings;
use super::secrets::Secrets;

const REFERENCE_PREFIX: &str = "poolkey:";
const REFERENCE_SEPARATOR: char = ':';

fn reference_for(label: &str, index: u64) -> String {
    format!("{REFERENCE_PREFIX}{label}{REFERENCE_SEPARATOR}{index}")
}

fn index_of(reference: &str) -> u64 {
    reference
        .rsplit(REFERENCE_SEPARATOR)
        .next()
        .and_then(|tail| tail.parse().ok())
        .unwrap_or(0)
}

fn clean_keys(keys: &[String]) -> Vec<String> {
    let mut cleaned: Vec<String> = Vec::new();
    for key in keys.iter().map(|key| key.trim()) {
        if !key.is_empty() && !cleaned.iter().any(|seen| seen == key) {
            cleaned.push(key.to_string());
        }
    }
    cleaned
}

pub fn extra_key_references(settings: &AgentSettings, label: &str) -> Vec<String> {
    settings
        .agent_key_pool
        .0
        .get(label)
        .cloned()
        .unwrap_or_default()
}

pub fn add_extra_keys(
    settings: &mut AgentSettings,
    secrets: &mut Secrets,
    label: &str,
    keys: &[String],
) {
    let mut references = extra_key_references(settings, label);
    let first = references
        .iter()
        .map(|r| index_of(r))
        .max()
        .map_or(1, |highest| highest + 1);
    for (offset, key) in clean_keys(keys).into_iter().enumerate() {
        let reference = reference_for(label, first + offset as u64);
        secrets.set(reference.clone(), key);
        references.push(reference);
    }
    store_references(settings, label, references);
}

pub fn replace_extra_keys(
    settings: &mut AgentSettings,
    secrets: &mut Secrets,
    label: &str,
    keys: &[String],
) {
    for reference in extra_key_references(settings, label) {
        secrets.set(reference, String::new());
    }
    store_references(settings, label, Vec::new());
    add_extra_keys(settings, secrets, label, keys);
}

pub fn remove_extra_key(
    settings: &mut AgentSettings,
    secrets: &mut Secrets,
    label: &str,
    reference: &str,
) -> bool {
    let mut references = extra_key_references(settings, label);
    let before = references.len();
    references.retain(|existing| existing != reference);
    if references.len() == before {
        return false;
    }
    secrets.set(reference.to_string(), String::new());
    store_references(settings, label, references);
    true
}

pub fn rekey_extra_keys(settings: &mut AgentSettings, from: &str, to: &str) {
    if from == to {
        return;
    }
    if let Some(references) = settings.agent_key_pool.0.remove(from) {
        settings.agent_key_pool.0.insert(to.to_string(), references);
    }
}

fn store_references(settings: &mut AgentSettings, label: &str, references: Vec<String>) {
    if references.is_empty() {
        settings.agent_key_pool.0.remove(label);
        return;
    }
    settings
        .agent_key_pool
        .0
        .insert(label.to_string(), references);
}
