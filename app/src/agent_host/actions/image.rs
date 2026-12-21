use agentic_core::agent::{ActionOutcome, image_description_observation};
use agentic_core::files::FileTools;
use agentic_core::settings::home_dir;
use agentic_linux::vision::see_image;
use serde_json::Value;
use tauri::Manager;

use super::completion::send_when_ready;
use crate::agent_host::PageExecutor;
use crate::state::AppState;

const IMAGE_PIXELS: f64 = 1.0;

pub fn describe_image(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let raw = action["path"].as_str().unwrap_or_default();
    let question = action["question"].as_str().unwrap_or_default().to_string();
    let files = FileTools::new(&executor.app.state::<AppState>().paths, &home_dir());
    let path = match files.resolve_image(raw) {
        Ok(target) => target.path,
        Err(error) => {
            return ActionOutcome::Continue {
                observation: format!("Error: {error}"),
            };
        }
    };
    executor.log(&format!("👁 describe_image {}", path.display()));
    send_when_ready(executor.completions.clone(), async move {
        let shown = path.to_string_lossy().into_owned();
        let seen = tokio::task::spawn_blocking(move || see_image(&path, IMAGE_PIXELS))
            .await
            .map_err(|error| error.to_string())
            .and_then(|result| result);
        image_description_observation(&shown, &question, seen)
    });
    ActionOutcome::Async
}
