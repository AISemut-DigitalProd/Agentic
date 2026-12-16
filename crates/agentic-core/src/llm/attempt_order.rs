use std::time::Instant;

use super::breaker::CircuitBreaker;
use super::model_spec::ModelSpec;
use super::switch_mode::{RoundRobinCursor, SwitchMode};

pub fn build_attempt_order(
    models: &[ModelSpec],
    priority_count: usize,
    mode: SwitchMode,
    breaker: &CircuitBreaker,
    cursor: &RoundRobinCursor,
    now: Instant,
) -> Vec<usize> {
    let total = models.len();
    if total == 0 {
        return Vec::new();
    }
    let raw = match mode {
        SwitchMode::Priority => (0..total).collect(),
        SwitchMode::RoundRobin => rotated(0, total, cursor),
        SwitchMode::PriorityRoundRobin => {
            let fixed = priority_count.min(total);
            let mut order: Vec<usize> = (0..fixed).collect();
            order.extend(rotated(fixed, total - fixed, cursor));
            order
        }
    };
    let active: Vec<usize> = raw
        .iter()
        .copied()
        .filter(|&index| !breaker.is_open(&models[index].key(), now))
        .collect();
    if active.is_empty() { raw } else { active }
}

fn rotated(offset: usize, length: usize, cursor: &RoundRobinCursor) -> Vec<usize> {
    if length == 0 {
        return Vec::new();
    }
    let start = cursor.next() % length;
    (0..length)
        .map(|step| offset + (start + step) % length)
        .collect()
}
