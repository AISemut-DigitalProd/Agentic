use std::time::Duration;

use javascriptcore::ValueExt;
use serde_json::Value;
use tauri::Webview;
use tokio::sync::oneshot;
use webkit2gtk::WebViewExt;
use webkit2gtk::gio::Cancellable;

pub const EVAL_TIMEOUT: Duration = Duration::from_secs(10);
pub const EVAL_TIMED_OUT: &str = "eval timed out";
const EVAL_DROPPED: &str = "eval callback dropped";
const COMPACT_JSON: u32 = 0;

type EvalResult = Result<Value, String>;

pub async fn eval(webview: &Webview, js: &str) -> EvalResult {
    eval_with_timeout(webview, js, EVAL_TIMEOUT).await
}

pub async fn eval_with_timeout(webview: &Webview, js: &str, limit: Duration) -> EvalResult {
    let (sender, receiver) = oneshot::channel::<EvalResult>();
    let script = js.to_string();
    webview
        .with_webview(move |platform| {
            platform.inner().evaluate_javascript(
                &script,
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

pub(super) fn js_value_to_json(value: &javascriptcore::Value) -> Value {
    if value.is_undefined() {
        return Value::Null;
    }
    value
        .to_json(COMPACT_JSON)
        .and_then(|text| serde_json::from_str(text.as_str()).ok())
        .unwrap_or(Value::Null)
}
