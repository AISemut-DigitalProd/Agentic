use std::time::Duration;

use serde_json::json;
use tauri::AppHandle;

use super::{Report, expect_value, wait_until_ready};
use crate::bridge::{EVAL_TIMED_OUT, eval, eval_with_timeout};
use crate::tabs::active_webview;

const SHORT_TIMEOUT: Duration = Duration::from_millis(50);
const BUSY_LOOP_JS: &str = "const t=Date.now();while(Date.now()-t<500){}";

pub async fn run(app: &AppHandle, report: &mut Report) {
    let Some(webview) = active_webview(app) else {
        report.record("eval_setup", Err("no active tab".into()));
        return;
    };
    if let Err(error) = wait_until_ready(&webview).await {
        report.record("eval_setup", Err(error));
        return;
    }
    report.record(
        "eval_arithmetic",
        expect_value(eval(&webview, "1+1").await, json!(2)),
    );
    report.record(
        "eval_string",
        expect_value(eval(&webview, "'a'+'b'").await, json!("ab")),
    );
    report.record(
        "eval_object",
        expect_value(eval(&webview, "({x:[1,2]})").await, json!({"x": [1, 2]})),
    );
    report.record(
        "eval_throw_is_err",
        expect_error(eval(&webview, "throw new Error('boom')").await, "boom"),
    );
    let timed_out = eval_with_timeout(&webview, BUSY_LOOP_JS, SHORT_TIMEOUT).await;
    let recovered = expect_value(eval(&webview, "1").await, json!(1));
    report.record(
        "eval_timeout_is_err",
        expect_error(timed_out, EVAL_TIMED_OUT).and(recovered),
    );
}

fn expect_error(actual: Result<serde_json::Value, String>, needle: &str) -> Result<(), String> {
    match actual {
        Err(error) if error.contains(needle) => Ok(()),
        Err(error) => Err(format!("error {error:?} lacks {needle:?}")),
        Ok(value) => Err(format!("expected error, got {value}")),
    }
}
