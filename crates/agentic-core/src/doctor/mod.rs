mod browser;
mod check;
mod deps;
mod keys;
mod ports;

pub use browser::BROWSER_CHECK_ID;
pub use check::{CheckResult, CheckStatus, DoctorReport, FixAction, FixKind};
pub use deps::{BWRAP_PROGRAM, OLLAMA_PROGRAM, TESSERACT_PROGRAM, WHISPER_PROGRAMS};
pub use keys::KEYS_CHECK_ID;
pub use ports::{BrowserProbe, CommandProbe, FixRunner, KeyTester};

pub struct Doctor<'a> {
    pub commands: &'a dyn CommandProbe,
    pub keys: &'a dyn KeyTester,
    pub browser: &'a dyn BrowserProbe,
}

impl Doctor<'_> {
    pub fn run(&self) -> DoctorReport {
        let mut checks = deps::check_dependencies(self.commands);
        checks.push(keys::check_api_keys(self.keys));
        checks.push(browser::check_browser(self.browser));
        DoctorReport { checks }
    }
}

pub fn apply_fix(runner: &dyn FixRunner, result: &CheckResult) -> Result<String, String> {
    let fix = result
        .fix
        .as_ref()
        .ok_or_else(|| format!("No fix available for {}", result.label))?;
    runner.run(fix.kind)
}
