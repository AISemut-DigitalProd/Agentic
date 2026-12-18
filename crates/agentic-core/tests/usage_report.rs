use agentic_core::usage::{Counter, Stats, civil_date, usage_report};

const DAY: u64 = 86_400;
const NOW: u64 = 60 * DAY;

fn counter(input: u64, output: u64, cache: u64, calls: u64) -> Counter {
    Counter {
        input,
        output,
        cache,
        calls,
    }
}

fn stats() -> Stats {
    let mut stats = Stats::default();
    stats.days.insert(civil_date(NOW), counter(10, 5, 0, 1));
    stats
        .days
        .insert(civil_date(NOW - 30 * DAY), counter(99, 0, 0, 1));
    stats.models.insert("small".into(), counter(1, 1, 1, 1));
    stats.models.insert("large".into(), counter(100, 50, 0, 3));
    stats
}

#[test]
fn report_covers_each_recent_day_oldest_first() {
    let report = usage_report(&stats(), NOW, 3);
    let dates: Vec<String> = report.days.iter().map(|day| day.date.clone()).collect();
    assert_eq!(
        dates,
        [
            civil_date(NOW - 2 * DAY),
            civil_date(NOW - DAY),
            civil_date(NOW)
        ]
    );
    assert_eq!(report.days[0].counter, Counter::default());
    assert_eq!(report.days[2].counter, counter(10, 5, 0, 1));
}

#[test]
fn models_are_sorted_by_total_tokens() {
    let report = usage_report(&stats(), NOW, 1);
    let models: Vec<&str> = report
        .models
        .iter()
        .map(|usage| usage.model.as_str())
        .collect();
    assert_eq!(models, ["large", "small"]);
}
