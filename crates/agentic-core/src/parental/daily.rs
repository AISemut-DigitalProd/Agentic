use serde::{Deserialize, Serialize};

use super::clock::SECS_PER_DAY;
use super::report::DailyReport;
use super::service::ParentalService;
use super::store_io::{load_json, save_json};
use crate::settings::{create_private_dir, write_private};

const REPORT_STATE_FILE: &str = "report_state.json";
const REPORTS_DIR: &str = "reports";
const AREA_REPORT_SENT: &str = "report-ready";
const HALF_DAY_SECS: u64 = SECS_PER_DAY / 2;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct ReportState {
    last_day: Option<u64>,
}

impl ParentalService {
    pub fn due_report(&self) -> Option<DailyReport> {
        if !self.configured() {
            return None;
        }
        let time = self.time();
        let state_file = self.dir.join(REPORT_STATE_FILE);
        let state: ReportState = load_json(&state_file);
        let due = time.minute_of_day() >= self.policy().report_minute
            && state.last_day != Some(time.day());
        if !due {
            return None;
        }
        let _guard = self.exclusive();
        let report = self.build_report_for(None);
        self.store_report(&report);
        let marked = ReportState {
            last_day: Some(report.day),
        };
        save_json(&state_file, &marked).ok()?;
        self.audit.decision(AREA_REPORT_SENT, true);
        Some(report)
    }

    pub fn stored_report_path(&self, day: u64) -> std::path::PathBuf {
        self.dir.join(REPORTS_DIR).join(format!("{day}.txt"))
    }

    pub(super) fn noon_of(&self, day: u64) -> u64 {
        let local = (day * SECS_PER_DAY + HALF_DAY_SECS) as i64;
        (local - self.clock.utc_offset_secs()).max(0) as u64
    }

    fn store_report(&self, report: &DailyReport) {
        let path = self.stored_report_path(report.day);
        if let Some(parent) = path.parent() {
            create_private_dir(parent).ok();
        }
        write_private(&path, &report.render()).ok();
    }
}
