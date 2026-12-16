use super::library::SkillLibrary;
use super::stats::SkillStats;

pub const NO_STATS: &str = "No skill usage records yet.";

impl SkillLibrary {
    pub fn format_stats(&self) -> String {
        let ledger = self.ledger();
        if ledger.is_empty() {
            return NO_STATS.into();
        }
        let mut items: Vec<(String, SkillStats)> = ledger.into_iter().collect();
        items.sort_by(|a, b| b.1.uses.cmp(&a.1.uses).then_with(|| a.0.cmp(&b.0)));
        items
            .iter()
            .map(|(name, stats)| stats_line(name, stats))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

fn stats_line(name: &str, stats: &SkillStats) -> String {
    let mut line = format!(
        "- {name}: used {}x ({} succeeded, {} failed)",
        stats.uses, stats.successes, stats.failures
    );
    if stats.revisions > 0 {
        line.push_str(&format!(", {} revision(s)", stats.revisions));
    }
    if let Some(error) = &stats.last_error {
        line.push_str(&format!(", last error: {error}"));
    }
    line
}
