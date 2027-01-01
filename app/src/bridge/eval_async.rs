use std::time::Duration;

use serde_json::Value;
use tauri::Webview;
use tokio::sync::oneshot;
#[cfg(target_os = "linux")]
use webkit2gtk::WebViewExt;
#[cfg(target_os = "linux")]
use webkit2gtk::gio::Cancellable;

use super::eval::EVAL_TIMED_OUT;
#[cfg(target_os = "linux")]
use super::eval::js_value_to_json;

const EVAL_DROPPED: &str = "eval callback dropped";

type EvalResult = Result<Value, String>;

#[cfg(target_os = "linux")]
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
    await_eval(receiver, limit).await
}

#[cfg(target_os = "macos")]
pub async fn eval_async(webview: &Webview, js: &str, limit: Duration) -> EvalResult {
    use std::cell::RefCell;

    use block2::RcBlock;
    use objc2::runtime::AnyObject;
    use objc2_foundation::{NSError, NSString};
    use objc2_web_kit::{WKContentWorld, WKWebView};

    let (sender, receiver) = oneshot::channel::<EvalResult>();
    let sender = RefCell::new(Some(sender));
    let body = format!("return await ({js});");
    webview
        .with_webview(move |platform| {
            let block = RcBlock::new(move |value: *mut AnyObject, error: *mut NSError| {
                let outcome = unsafe { super::eval::ns_eval_outcome(value, error) };
                if let Some(tx) = sender.borrow_mut().take() {
                    let _ = tx.send(outcome);
                }
            });
            unsafe {
                let mtm = objc2::MainThreadMarker::new_unchecked();
                let view = &*(platform.inner() as *const WKWebView);
                let source = NSString::from_str(&body);
                let world = WKContentWorld::pageWorld(mtm);
                view.callAsyncJavaScript_arguments_inFrame_inContentWorld_completionHandler(
                    &source,
                    None,
                    None,
                    &world,
                    Some(&block),
                );
            }
        })
        .map_err(|error| error.to_string())?;
    await_eval(receiver, limit).await
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub async fn eval_async(_webview: &Webview, _js: &str, _limit: Duration) -> EvalResult {
    Err("eval_async is not implemented on this operating system".into())
}

async fn await_eval(receiver: oneshot::Receiver<EvalResult>, limit: Duration) -> EvalResult {
    match tokio::time::timeout(limit, receiver).await {
        Ok(Ok(outcome)) => outcome,
        Ok(Err(_)) => Err(EVAL_DROPPED.into()),
        Err(_) => Err(EVAL_TIMED_OUT.into()),
    }
}
