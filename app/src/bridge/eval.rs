use std::time::Duration;

#[cfg(target_os = "linux")]
use javascriptcore::ValueExt;
use serde_json::Value;
use tauri::Webview;
use tokio::sync::oneshot;
#[cfg(target_os = "linux")]
use webkit2gtk::WebViewExt;
#[cfg(target_os = "linux")]
use webkit2gtk::gio::Cancellable;

pub const EVAL_TIMEOUT: Duration = Duration::from_secs(10);
pub const EVAL_TIMED_OUT: &str = "eval timed out";
const EVAL_DROPPED: &str = "eval callback dropped";
#[cfg(target_os = "linux")]
const COMPACT_JSON: u32 = 0;

type EvalResult = Result<Value, String>;

pub async fn eval(webview: &Webview, js: &str) -> EvalResult {
    eval_with_timeout(webview, js, EVAL_TIMEOUT).await
}

#[cfg(target_os = "linux")]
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
    await_eval(receiver, limit).await
}

#[cfg(target_os = "macos")]
pub async fn eval_with_timeout(webview: &Webview, js: &str, limit: Duration) -> EvalResult {
    use std::cell::RefCell;

    use block2::RcBlock;
    use objc2::runtime::AnyObject;
    use objc2_foundation::{NSError, NSString};
    use objc2_web_kit::WKWebView;

    let (sender, receiver) = oneshot::channel::<EvalResult>();
    let sender = RefCell::new(Some(sender));
    let script = js.to_string();
    webview
        .with_webview(move |platform| {
            let block = RcBlock::new(move |value: *mut AnyObject, error: *mut NSError| {
                let outcome = unsafe { ns_eval_outcome(value, error) };
                if let Some(tx) = sender.borrow_mut().take() {
                    let _ = tx.send(outcome);
                }
            });
            unsafe {
                let view = &*(platform.inner() as *const WKWebView);
                let source = NSString::from_str(&script);
                view.evaluateJavaScript_completionHandler(&source, Some(&block));
            }
        })
        .map_err(|error| error.to_string())?;
    await_eval(receiver, limit).await
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub async fn eval_with_timeout(_webview: &Webview, _js: &str, _limit: Duration) -> EvalResult {
    Err("eval is not implemented on this operating system".into())
}

async fn await_eval(receiver: oneshot::Receiver<EvalResult>, limit: Duration) -> EvalResult {
    match tokio::time::timeout(limit, receiver).await {
        Ok(Ok(outcome)) => outcome,
        Ok(Err(_)) => Err(EVAL_DROPPED.into()),
        Err(_) => Err(EVAL_TIMED_OUT.into()),
    }
}

#[cfg(target_os = "linux")]
pub(super) fn js_value_to_json(value: &javascriptcore::Value) -> Value {
    if value.is_undefined() {
        return Value::Null;
    }
    value
        .to_json(COMPACT_JSON)
        .and_then(|text| serde_json::from_str(text.as_str()).ok())
        .unwrap_or(Value::Null)
}

#[cfg(target_os = "macos")]
pub(super) unsafe fn ns_eval_outcome(
    value: *mut objc2::runtime::AnyObject,
    error: *mut objc2_foundation::NSError,
) -> EvalResult {
    use objc2_foundation::{NSJSONSerialization, NSJSONWritingOptions};

    if !error.is_null() {
        let err = unsafe { &*error };
        let desc = err.localizedDescription().to_string();
        let key = objc2_foundation::NSString::from_str("WKJavaScriptExceptionMessage");
        let detail = err
            .userInfo()
            .objectForKey(&key)
            .and_then(|obj| obj.downcast::<objc2_foundation::NSString>().ok())
            .map(|msg| msg.to_string());
        return match detail {
            Some(msg) if !msg.is_empty() => Err(format!("{desc}: {msg}")),
            _ => Err(desc),
        };
    }
    if value.is_null() {
        return Ok(Value::Null);
    }
    let obj = unsafe { &*value };
    if let Ok(data) = unsafe {
        NSJSONSerialization::dataWithJSONObject_options_error(
            obj,
            NSJSONWritingOptions::FragmentsAllowed,
        )
    } {
        let parsed = unsafe { serde_json::from_slice(data.as_bytes_unchecked()) };
        if let Ok(json) = parsed {
            return Ok(json);
        }
    }
    Ok(Value::Null)
}
