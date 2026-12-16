use super::capabilities::{apply_capabilities, probe_capabilities};
use super::model_spec::ModelSpec;

pub async fn resolve_models(http: &reqwest::Client, models: Vec<ModelSpec>) -> Vec<ModelSpec> {
    let mut resolved = Vec::with_capacity(models.len());
    for mut spec in models {
        if spec.model.trim().is_empty() {
            let Ok(caps) = probe_capabilities(http, &spec.base_url, &spec.api_key).await else {
                continue;
            };
            let Some(first) = caps.model_ids.first() else {
                continue;
            };
            spec.model = first.clone();
            apply_capabilities(&mut spec, &caps);
        }
        resolved.push(spec);
    }
    resolved
}
