use serde_json::Value;

use super::error::ParentalError;
use super::policy::ParentalPolicy;

pub(super) fn apply_patch(
    policy: &ParentalPolicy,
    patch: &Value,
) -> Result<ParentalPolicy, ParentalError> {
    let mut merged = serde_json::to_value(policy).map_err(storage)?;
    merge(&mut merged, patch);
    serde_json::from_value(merged).map_err(storage)
}

fn merge(base: &mut Value, patch: &Value) {
    let (Some(base_map), Some(patch_map)) = (base.as_object_mut(), patch.as_object()) else {
        *base = patch.clone();
        return;
    };
    for (key, value) in patch_map {
        match base_map.get_mut(key) {
            Some(existing) if existing.is_object() && value.is_object() => merge(existing, value),
            _ => {
                base_map.insert(key.clone(), value.clone());
            }
        }
    }
}

fn storage(error: serde_json::Error) -> ParentalError {
    ParentalError::Storage(error.to_string())
}
