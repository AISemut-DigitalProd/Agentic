use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::clock::LocalTime;
use super::error::ParentalError;
use super::session::ParentSession;
use super::store_io::{load_json, save_json};

const SECS_PER_MINUTE: u64 = 60;
const USAGE_FILE: &str = "usage.json";
const KEPT_DAYS: usize = 60;
pub const BEDTIME_MESSAGE: &str =
    "Sekarang waktunya tidur. Istirahat dulu ya, sampai ketemu besok!";
pub const QUOTA_MESSAGE: &str =
    "Waktu layar hari ini sudah habis. Kerja bagus, sampai ketemu besok!";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Window {
    pub start_minute: u32,
    pub end_minute: u32,
}

impl Window {
    pub fn contains(&self, minute: u32) -> bool {
        if self.start_minute <= self.end_minute {
            return minute >= self.start_minute && minute < self.end_minute;
        }
        minute >= self.start_minute || minute < self.end_minute
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TimeLimits {
    pub daily_minutes: Option<u32>,
    pub bedtime: Option<Window>,
    pub study_windows: Vec<Window>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DayUsage {
    pub used_secs: u64,
    pub extra_minutes: u32,
}

impl DayUsage {
    pub fn used_minutes(&self) -> u32 {
        (self.used_secs / SECS_PER_MINUTE) as u32
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Access {
    Open,
    StudyOnly,
    Locked { message: String },
}

impl TimeLimits {
    pub fn evaluate(&self, usage: &DayUsage, time: LocalTime) -> Access {
        if self
            .bedtime
            .is_some_and(|window| window.contains(time.minute_of_day()))
        {
            return Access::Locked {
                message: BEDTIME_MESSAGE.to_string(),
            };
        }
        if let Some(daily) = self.daily_minutes {
            let allowed_secs = u64::from(daily + usage.extra_minutes) * SECS_PER_MINUTE;
            if usage.used_secs >= allowed_secs {
                return Access::Locked {
                    message: QUOTA_MESSAGE.to_string(),
                };
            }
        }
        let minute = time.minute_of_day();
        if self
            .study_windows
            .iter()
            .any(|window| window.contains(minute))
        {
            return Access::StudyOnly;
        }
        Access::Open
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct UsageFile {
    days: BTreeMap<u64, DayUsage>,
}

#[derive(Debug, Clone)]
pub struct UsageLedger {
    file: PathBuf,
}

impl UsageLedger {
    pub fn in_dir(dir: &std::path::Path) -> Self {
        Self {
            file: dir.join(USAGE_FILE),
        }
    }

    pub fn usage_on(&self, day: u64) -> DayUsage {
        self.load().days.remove(&day).unwrap_or_default()
    }

    pub fn record_usage(&self, day: u64, secs: u64) -> Result<(), ParentalError> {
        self.update(day, |usage| usage.used_secs += secs)
    }

    pub fn grant_extra_time(
        &self,
        session: &ParentSession,
        time: LocalTime,
        minutes: u32,
    ) -> Result<(), ParentalError> {
        session.ensure_valid(time.now)?;
        self.update(time.day(), |usage| usage.extra_minutes += minutes)
    }

    fn update(&self, day: u64, change: impl FnOnce(&mut DayUsage)) -> Result<(), ParentalError> {
        let mut file = self.load();
        change(file.days.entry(day).or_default());
        while file.days.len() > KEPT_DAYS {
            file.days.pop_first();
        }
        save_json(&self.file, &file)
    }

    fn load(&self) -> UsageFile {
        load_json(&self.file)
    }
}
