use serde_json::Value;

const MODELS_KEY: &str = "models";
const LIMIT_KEY: &str = "limit";
const CONTEXT_KEY: &str = "context";

pub fn context_window_from(registry: &Value, provider: &str, model: &str) -> Option<u64> {
    registry
        .get(provider)?
        .get(MODELS_KEY)?
        .get(model)?
        .get(LIMIT_KEY)?
        .get(CONTEXT_KEY)?
        .as_u64()
        .filter(|context| *context > 0)
}

pub fn is_valid_registry(registry: &Value) -> bool {
    registry.as_object().is_some_and(|map| !map.is_empty())
}
