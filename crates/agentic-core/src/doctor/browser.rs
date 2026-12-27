use super::check::{CheckResult, FixKind};
use super::ports::BrowserProbe;
use crate::ui_text::{
    DOCTOR_BROWSER_CONNECTED, DOCTOR_BROWSER_DISCONNECTED, DOCTOR_BROWSER_LABEL, localize,
};

pub const BROWSER_CHECK_ID: &str = "browser";

pub fn check_browser(probe: &dyn BrowserProbe) -> CheckResult {
    if probe.is_connected() {
        return CheckResult::passed(
            BROWSER_CHECK_ID,
            localize(DOCTOR_BROWSER_LABEL),
            localize(DOCTOR_BROWSER_CONNECTED).into(),
        );
    }
    CheckResult::failed(
        BROWSER_CHECK_ID,
        localize(DOCTOR_BROWSER_LABEL),
        localize(DOCTOR_BROWSER_DISCONNECTED).into(),
        Some(FixKind::ReconnectBrowser),
    )
}
