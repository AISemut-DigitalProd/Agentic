use serde::{Deserialize, Serialize};

pub const JOB_ID_PREFIX: &str = "job-";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduledJob {
    pub id: String,
    pub expr: String,
    pub prompt: String,
    #[serde(default = "enabled_by_default")]
    pub enabled: bool,
    #[serde(default)]
    pub last_run_at: u64,
    #[serde(default)]
    pub next_run_at: u64,
}

fn enabled_by_default() -> bool {
    true
}

pub fn next_job_id(jobs: &[ScheduledJob]) -> String {
    let highest = jobs
        .iter()
        .filter_map(|job| job.id.strip_prefix(JOB_ID_PREFIX))
        .filter_map(|number| number.parse::<u64>().ok())
        .max()
        .unwrap_or_default();
    let mut number = highest.saturating_add(1).max(jobs.len() as u64 + 1);
    while jobs
        .iter()
        .any(|job| job.id == format!("{JOB_ID_PREFIX}{number}"))
    {
        number += 1;
    }
    format!("{JOB_ID_PREFIX}{number}")
}
