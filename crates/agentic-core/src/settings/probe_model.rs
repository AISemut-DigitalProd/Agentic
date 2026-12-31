use super::model_entry::ModelEntryForm;
use crate::llm::ModelSpec;

pub fn probe_model(entry: &ModelEntryForm, stored: &ModelSpec) -> ModelSpec {
    let mut model = stored.clone();
    model.label = entry.display_label();
    model.base_url = normalized(&entry.base_url).to_string();
    model.model = entry.model.trim().to_string();
    let typed_key = entry.api_key.trim();
    if !typed_key.is_empty() {
        model.api_key = typed_key.to_string();
    } else if endpoint_changed(&stored.base_url, &model.base_url) {
        model.api_key.clear();
    }
    model
}

fn endpoint_changed(stored: &str, current: &str) -> bool {
    let stored = normalized(stored);
    !stored.is_empty() && stored != normalized(current)
}

fn normalized(url: &str) -> &str {
    url.trim().trim_end_matches('/')
}
