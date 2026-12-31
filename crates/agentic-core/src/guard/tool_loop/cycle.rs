use std::collections::{HashSet, VecDeque};

use super::signature::ToolCallSignature;

pub const CYCLE_MIN_PERIOD: usize = 2;
pub const CYCLE_MAX_PERIOD: usize = 4;
pub const CYCLE_WARN_AFTER: u32 = 2;
pub const CYCLE_HALT_AFTER: u32 = 4;
const HISTORY_LIMIT: usize = CYCLE_MAX_PERIOD * CYCLE_HALT_AFTER as usize;

type Entry = (ToolCallSignature, u64);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cycle {
    pub cycles: u32,
    pub tools: Vec<String>,
}

#[derive(Debug, Default)]
pub struct CycleDetector {
    history: VecDeque<Entry>,
}

impl CycleDetector {
    pub fn record(&mut self, signature: &ToolCallSignature, digest: u64) {
        if self.history.len() == HISTORY_LIMIT {
            self.history.pop_front();
        }
        self.history.push_back((signature.clone(), digest));
    }

    pub fn detect(&self) -> Option<Cycle> {
        let entries: Vec<&Entry> = self.history.iter().collect();
        (CYCLE_MIN_PERIOD..=CYCLE_MAX_PERIOD)
            .filter_map(|period| cycle_of(&entries, period))
            .max_by_key(|cycle| cycle.cycles)
    }
}

fn cycle_of(entries: &[&Entry], period: usize) -> Option<Cycle> {
    if entries.len() < period * CYCLE_WARN_AFTER as usize {
        return None;
    }
    let pattern = &entries[entries.len() - period..];
    if distinct_signatures(pattern) < CYCLE_MIN_PERIOD {
        return None;
    }
    let cycles = entries
        .rchunks_exact(period)
        .take_while(|chunk| *chunk == pattern)
        .count() as u32;
    (cycles >= CYCLE_WARN_AFTER).then(|| Cycle {
        cycles,
        tools: distinct_tools(pattern),
    })
}

fn distinct_signatures(pattern: &[&Entry]) -> usize {
    pattern
        .iter()
        .map(|(signature, _)| signature)
        .collect::<HashSet<_>>()
        .len()
}

fn distinct_tools(pattern: &[&Entry]) -> Vec<String> {
    let mut tools: Vec<String> = Vec::new();
    for (signature, _) in pattern {
        if !tools.contains(&signature.tool) {
            tools.push(signature.tool.clone());
        }
    }
    tools
}
