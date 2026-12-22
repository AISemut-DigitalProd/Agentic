use super::check::{CheckResult, FixKind};
use super::ports::BrowserProbe;

pub const BROWSER_CHECK_ID: &str = "browser";
const BROWSER_LABEL: &str = "Browser connection";

pub fn check_browser(probe: &dyn BrowserProbe) -> CheckResult {
    if probe.is_connected() {
        return CheckResult::passed(BROWSER_CHECK_ID, BROWSER_LABEL, "Connected".into());
    }
    CheckResult::failed(
        BROWSER_CHECK_ID,
        BROWSER_LABEL,
        "The browser is not connected".into(),
        Some(FixKind::ReconnectBrowser),
    )
}
