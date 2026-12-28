use serde::Serialize;
use serde_json::Value;

const MODELS_KEY: &str = "models";
const LIMIT_KEY: &str = "limit";
const CONTEXT_KEY: &str = "context";
const COST_KEY: &str = "cost";
const INPUT_KEY: &str = "input";
const OUTPUT_KEY: &str = "output";
const NAME_KEY: &str = "name";
const PROVIDER_SEPARATOR: char = '/';

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogEntry {
    pub provider: String,
    pub id: String,
    pub name: String,
    pub context_window: Option<u64>,
    pub input_usd_per_mtok: Option<f64>,
    pub output_usd_per_mtok: Option<f64>,
}

fn entry_of(provider: &str, id: &str, model: &Value) -> CatalogEntry {
    CatalogEntry {
        provider: provider.to_string(),
        id: id.to_string(),
        name: model[NAME_KEY].as_str().unwrap_or(id).to_string(),
        context_window: positive_context(model),
        input_usd_per_mtok: model[COST_KEY][INPUT_KEY].as_f64(),
        output_usd_per_mtok: model[COST_KEY][OUTPUT_KEY].as_f64(),
    }
}

fn positive_context(model: &Value) -> Option<u64> {
    model[LIMIT_KEY][CONTEXT_KEY]
        .as_u64()
        .filter(|context| *context > 0)
}

fn all_models(registry: &Value) -> impl Iterator<Item = (&str, &str, &Value)> {
    registry
        .as_object()
        .into_iter()
        .flatten()
        .flat_map(|(provider, entry)| {
            entry[MODELS_KEY]
                .as_object()
                .into_iter()
                .flatten()
                .map(move |(id, model)| (provider.as_str(), id.as_str(), model))
        })
}

pub fn catalog_entries(registry: &Value, query: &str, limit: usize) -> Vec<CatalogEntry> {
    let needle = query.trim().to_ascii_lowercase();
    all_models(registry)
        .map(|(provider, id, model)| entry_of(provider, id, model))
        .filter(|entry| matches_query(entry, &needle))
        .take(limit)
        .collect()
}

fn matches_query(entry: &CatalogEntry, needle: &str) -> bool {
    needle.is_empty()
        || [&entry.provider, &entry.id, &entry.name]
            .iter()
            .any(|field| field.to_ascii_lowercase().contains(needle))
}

fn find_model<'a>(registry: &'a Value, model_id: &str) -> Option<&'a Value> {
    let bare = model_id
        .rsplit(PROVIDER_SEPARATOR)
        .next()
        .unwrap_or(model_id);
    [model_id, bare].into_iter().find_map(|wanted| {
        all_models(registry)
            .find(|(_, id, _)| *id == wanted)
            .map(|(_, _, model)| model)
    })
}

pub fn context_window_for_model(registry: &Value, model_id: &str) -> Option<u64> {
    positive_context(find_model(registry, model_id)?)
}

pub fn price_for_model(registry: &Value, model_id: &str) -> Option<(f64, f64)> {
    let model = find_model(registry, model_id)?;
    Some((
        model[COST_KEY][INPUT_KEY].as_f64()?,
        model[COST_KEY][OUTPUT_KEY].as_f64()?,
    ))
}
