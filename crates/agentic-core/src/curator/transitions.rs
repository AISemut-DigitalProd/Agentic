use std::fs;

use super::archive::archive_skill;
use super::config::CuratorConfig;
use super::usage::{SkillState, UsageRecord, UsageStore, fresh};
use crate::skills::{SkillEntry, SkillLibrary, stats_for};
use crate::write_approval::is_agent_made_markdown;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TransitionCounts {
    pub checked: u32,
    pub seeded: u32,
    pub marked_stale: u32,
    pub archived: u32,
    pub reactivated: u32,
}

pub fn apply_transitions(
    library: &SkillLibrary,
    store: &UsageStore,
    config: &CuratorConfig,
    now: u64,
) -> TransitionCounts {
    let mut counts = TransitionCounts::default();
    let mut usage = store.load();
    let ledger = library.ledger();
    for entry in library
        .entries()
        .iter()
        .filter(|entry| is_agent_made(entry))
    {
        counts.checked += 1;
        let Some(record) = usage.get_mut(&entry.name) else {
            usage.insert(entry.name.clone(), fresh(now));
            counts.seeded += 1;
            continue;
        };
        if record.pinned {
            continue;
        }
        let stats = stats_for(&ledger, &entry.name);
        let anchor = record
            .latest_activity()
            .max(stats.map_or(0, |s| s.last_used_at.max(s.last_patched_at)))
            .max(record.created_at);
        let never_used = record.use_count == 0 && stats.is_none_or(|s| s.uses == 0);
        let target = target_state(anchor, never_used, now, config);
        move_to(library, entry, record, target, now, &mut counts);
    }
    store.save(&usage);
    counts
}

fn is_agent_made(entry: &SkillEntry) -> bool {
    fs::read_to_string(&entry.path).is_ok_and(|text| is_agent_made_markdown(&text))
}

fn target_state(anchor: u64, never_used: bool, now: u64, config: &CuratorConfig) -> SkillState {
    let age = now.saturating_sub(anchor);
    if never_used && age < config.stale_after_secs {
        return SkillState::Active;
    }
    if age >= config.archive_after_secs {
        return SkillState::Archived;
    }
    if age >= config.stale_after_secs {
        return SkillState::Stale;
    }
    SkillState::Active
}

fn move_to(
    library: &SkillLibrary,
    entry: &SkillEntry,
    record: &mut UsageRecord,
    target: SkillState,
    now: u64,
    counts: &mut TransitionCounts,
) {
    match (record.state, target) {
        (_, SkillState::Archived) => {
            if archive_skill(library, entry, now).is_ok() {
                record.state = SkillState::Archived;
                counts.archived += 1;
            }
        }
        (SkillState::Active, SkillState::Stale) => {
            record.state = SkillState::Stale;
            counts.marked_stale += 1;
        }
        (SkillState::Stale, SkillState::Active) => {
            record.state = SkillState::Active;
            counts.reactivated += 1;
        }
        _ => {}
    }
}
