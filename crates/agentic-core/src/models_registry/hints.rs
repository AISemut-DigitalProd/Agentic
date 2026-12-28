use serde_json::Value;

use super::catalog::{context_window_for_model, price_for_model};
use crate::llm::{ModelSpec, Price, SavingPolicy};

pub fn fill_context_hints(models: &mut [ModelSpec], registry: &Value) {
    for model in models.iter_mut().filter(|model| model.context_tokens == 0) {
        let hinted = context_window_for_model(registry, &model.model)
            .and_then(|context| u32::try_from(context).ok());
        if let Some(context) = hinted {
            model.context_tokens = context;
        }
    }
}

pub fn apply_registry_prices(policy: &mut SavingPolicy, models: &[ModelSpec], registry: &Value) {
    if let Some(price) = models.first().and_then(|model| price_of(registry, model)) {
        policy.main_price = price;
    }
    let cheap = models
        .iter()
        .find(|model| model.matches_label(&policy.cheap_model_label));
    if let Some(price) = cheap.and_then(|model| price_of(registry, model)) {
        policy.cheap_price = price;
    }
}

fn price_of(registry: &Value, model: &ModelSpec) -> Option<Price> {
    let (input, output) = price_for_model(registry, &model.model)?;
    Some(Price {
        input_usd_per_mtok: input,
        output_usd_per_mtok: output,
    })
}
