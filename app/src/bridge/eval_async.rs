use std::time::Duration;

use serde_json::Value;
use tauri::Webview;
use tokio::sync::oneshot;
use webkit2gtk::WebViewExt;
use webkit2gtk::gio::Cancellable;

use super::eval::{EVAL_TIMED_OUT, js_value_to_json};

const EVAL_DROPPED: &str = "eval callback dropped";

type EvalResult = Result<Value, String>;

pub async fn eval_async(webview: &Webview, js: &str, limit: Duration) -> EvalResult {
    let (sender, receiver) = oneshot::channel::<EvalResult>();
    let body = format!("return await ({js});");
    webview
        .with_webview(move |platform| {
            platform.inner().call_async_javascript_function(
                &body,
                None,
                None,
                None,
                None::<&Cancellable>,
                move |result| {
                    let outcome = result
                        .map(|value| js_value_to_json(&value))
                        .map_err(|error| error.message().to_string());
                    let _ = sender.send(outcome);
                },
            );
        })
        .map_err(|error| error.to_string())?;
    match tokio::time::timeout(limit, receiver).await {
        Ok(Ok(outcome)) => outcome,
        Ok(Err(_)) => Err(EVAL_DROPPED.into()),
        Err(_) => Err(EVAL_TIMED_OUT.into()),
    }
}
