use std::time::Duration;

use super::capabilities::fetch_model_ids;
use super::model_spec::ModelSpec;
use super::transport::CONNECT_TIMEOUT;
use crate::ui_text::{CONNECTION_TIMEOUT_ERROR, MODEL_NOT_CONFIGURED_ERROR};

pub const MODEL_LIST_TIMEOUT: Duration = Duration::from_secs(15);

pub async fn list_models(model: ModelSpec, timeout: Duration) -> Result<Vec<String>, String> {
    if !model.is_configured() {
        return Err(MODEL_NOT_CONFIGURED_ERROR.to_string());
    }
    tokio::time::timeout(timeout, request_ids(model))
        .await
        .unwrap_or_else(|_| Err(CONNECTION_TIMEOUT_ERROR.to_string()))
}

async fn request_ids(model: ModelSpec) -> Result<Vec<String>, String> {
    let http = reqwest::Client::builder()
        .connect_timeout(CONNECT_TIMEOUT)
        .build()
        .map_err(|error| error.to_string())?;
    let mut ids = fetch_model_ids(&http, &model.base_url, &model.api_key).await?;
    ids.sort_unstable();
    ids.dedup();
    Ok(ids)
}
