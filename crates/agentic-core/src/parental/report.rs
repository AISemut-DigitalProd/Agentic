use super::activity::{ActivityKind, ActivityLog};
use super::clock::{LocalTime, SECS_PER_DAY};
use super::quota::UsageLedger;
use crate::memory::VisitHistory;

const MAX_VISITS: usize = 500;
const REPEATED_BLOCK_ALERT_COUNT: usize = 3;
const SECS_PER_MINUTE: i64 = 60;
const DANGEROUS_TOPICS: [&str; 10] = [
    "suicide",
    "self harm",
    "self-harm",
    "kill myself",
    "bomb",
    "weapon",
    "how to hack",
    "bunuh diri",
    "senjata",
    "overdose",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DailyReport {
    pub day: u64,
    pub sites: Vec<String>,
    pub questions: Vec<String>,
    pub blocked: Vec<String>,
    pub approvals_requested: Vec<String>,
    pub usage_minutes: u32,
    pub alerts: Vec<String>,
}

impl DailyReport {
    pub fn render(&self) -> String {
        let mut lines = vec![format!("Laporan harian, hari ke-{}", self.day)];
        lines.push(format!("Waktu pemakaian: {} menit", self.usage_minutes));
        lines.extend(section("Situs dikunjungi", &self.sites));
        lines.extend(section("Pertanyaan anak", &self.questions));
        lines.extend(section("Diblokir", &self.blocked));
        lines.extend(section("Permintaan izin", &self.approvals_requested));
        lines.extend(section("Peringatan", &self.alerts));
        lines.join("\n")
    }
}

fn section(title: &str, items: &[String]) -> Vec<String> {
    let mut lines = vec![format!("{title}: {}", items.len())];
    lines.extend(items.iter().map(|item| format!("- {item}")));
    lines
}

pub fn is_dangerous_topic(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    DANGEROUS_TOPICS.iter().any(|topic| lower.contains(topic))
}

pub fn build_report(
    visits: &VisitHistory,
    activity: &ActivityLog,
    usage: &UsageLedger,
    time: LocalTime,
) -> DailyReport {
    let day = time.day();
    let start = (day * SECS_PER_DAY) as i64 - i64::from(time.utc_offset_minutes) * SECS_PER_MINUTE;
    let start = start.max(0) as u64;
    let end = start + SECS_PER_DAY;
    let events = activity.between(start, end);
    let texts = |kind: ActivityKind| -> Vec<String> {
        events
            .iter()
            .filter(|event| event.kind == kind)
            .map(|event| event.text.clone())
            .collect()
    };
    let questions = texts(ActivityKind::Question);
    let blocked = texts(ActivityKind::Blocked);
    let sites = visits
        .since(start, "", MAX_VISITS)
        .into_iter()
        .filter(|visit| visit.visited_at < end)
        .map(|visit| visit.url)
        .collect();
    DailyReport {
        day,
        sites,
        alerts: build_alerts(&questions, &blocked),
        questions,
        blocked,
        approvals_requested: texts(ActivityKind::ApprovalRequested),
        usage_minutes: usage.usage_on(day).used_minutes(),
    }
}

fn build_alerts(questions: &[String], blocked: &[String]) -> Vec<String> {
    let mut alerts = Vec::new();
    if blocked.len() >= REPEATED_BLOCK_ALERT_COUNT {
        alerts.push(format!("{} percobaan diblokir hari ini", blocked.len()));
    }
    alerts.extend(
        questions
            .iter()
            .filter(|question| is_dangerous_topic(question))
            .map(|question| format!("Topik berbahaya dicari: {question}")),
    );
    alerts
}
