use std::fs;
use std::path::Path;

use serde::Serialize;
use serde::de::DeserializeOwned;

use super::error::ParentalError;
use crate::settings::{create_private_dir, write_private};

fn storage(error: impl ToString) -> ParentalError {
    ParentalError::Storage(error.to_string())
}

pub fn load_json<T: DeserializeOwned + Default>(path: &Path) -> T {
    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn save_json<T: Serialize>(path: &Path, value: &T) -> Result<(), ParentalError> {
    if let Some(parent) = path.parent() {
        create_private_dir(parent).map_err(storage)?;
    }
    let text = serde_json::to_string_pretty(value).map_err(storage)?;
    write_private(path, &text).map_err(storage)
}
