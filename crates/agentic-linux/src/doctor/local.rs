use agentic_core::doctor::{Doctor, DoctorReport};
use agentic_core::llm::KeyStatus;

use super::{PathCommandProbe, SnapshotKeyTester, StaticBrowserProbe};

pub fn run_local_doctor(keys: Vec<KeyStatus>, browser_connected: bool) -> DoctorReport {
    let commands = PathCommandProbe::from_env();
    let keys = SnapshotKeyTester::new(keys);
    let browser = StaticBrowserProbe::new(browser_connected);
    Doctor {
        commands: &commands,
        keys: &keys,
        browser: &browser,
    }
    .run()
}
