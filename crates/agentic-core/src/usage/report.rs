use serde::Serialize;

use super::calendar::civil_date;
use super::stats::{Counter, Stats};

pub const REPORT_DAYS: usize = 14;
const SECONDS_PER_DAY: u64 = 86_400;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DayUsage {
    pub date: String,
    #[serde(flatten)]
    pub counter: Counter,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ModelUsage {
    pub model: String,
    #[serde(flatten)]
    pub counter: Counter,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UsageReport {
    pub days: Vec<DayUsage>,
    pub models: Vec<ModelUsage>,
    pub total: Counter,
}

pub fn usage_report(stats: &Stats, now: u64, day_count: usize) -> UsageReport {
    UsageReport {
        days: recent_days(stats, now, day_count),
        models: models_by_total(stats),
        total: Counter {
            input: stats.input,
            output: stats.output,
            cache: stats.cache,
            calls: stats.calls,
        },
    }
}

fn recent_days(stats: &Stats, now: u64, day_count: usize) -> Vec<DayUsage> {
    (0..day_count as u64)
        .rev()
        .map(|back| civil_date(now.saturating_sub(back * SECONDS_PER_DAY)))
        .map(|date| DayUsage {
            counter: stats.days.get(&date).cloned().unwrap_or_default(),
            date,
        })
        .collect()
}

fn models_by_total(stats: &Stats) -> Vec<ModelUsage> {
    let mut models: Vec<ModelUsage> = stats
        .models
        .iter()
        .map(|(model, counter)| ModelUsage {
            model: model.clone(),
            counter: counter.clone(),
        })
        .collect();
    models.sort_by_key(|usage| std::cmp::Reverse(token_total(&usage.counter)));
    models
}

fn token_total(counter: &Counter) -> u64 {
    counter.input + counter.output + counter.cache
}
