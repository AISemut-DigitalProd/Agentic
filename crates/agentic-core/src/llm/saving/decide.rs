use serde::Serialize;

use super::kind::{TaskKind, classify_task};
use super::policy::SavingPolicy;
use super::ram::RamMonitor;
use crate::llm::ModelSpec;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Target {
    Local,
    Cheap,
    Main,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    Disabled,
    HeavyKind,
    TooLong,
    LocalAvailable,
    LowRam,
    NoLocalModel,
    NoCheapModel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Decision {
    pub kind: TaskKind,
    pub target: Target,
    pub reason: Reason,
}

fn decision(kind: TaskKind, target: Target, reason: Reason) -> Decision {
    Decision {
        kind,
        target,
        reason,
    }
}

fn cheap_or_main(policy: &SavingPolicy, kind: TaskKind, reason: Reason) -> Decision {
    if policy.cheap_model_label.trim().is_empty() {
        return decision(kind, Target::Main, Reason::NoCheapModel);
    }
    decision(kind, Target::Cheap, reason)
}

fn light_decision(policy: &SavingPolicy, ram: &dyn RamMonitor, kind: TaskKind) -> Decision {
    if policy.local_model_label.trim().is_empty() {
        return cheap_or_main(policy, kind, Reason::NoLocalModel);
    }
    match ram.free_mb() {
        Some(free) if free >= policy.min_free_ram_mb => {
            decision(kind, Target::Local, Reason::LocalAvailable)
        }
        _ => cheap_or_main(policy, kind, Reason::LowRam),
    }
}

pub fn route_task(policy: &SavingPolicy, ram: &dyn RamMonitor, prompt: &str) -> Decision {
    let kind = classify_task(prompt);
    if !policy.enabled {
        return decision(kind, Target::Main, Reason::Disabled);
    }
    if !policy.light_kinds.contains(&kind) {
        return decision(kind, Target::Main, Reason::HeavyKind);
    }
    if prompt.len() > policy.max_light_chars {
        return decision(kind, Target::Main, Reason::TooLong);
    }
    light_decision(policy, ram, kind)
}

pub fn target_label(policy: &SavingPolicy, target: Target) -> Option<&str> {
    match target {
        Target::Local => Some(policy.local_model_label.as_str()),
        Target::Cheap => Some(policy.cheap_model_label.as_str()),
        Target::Main => None,
    }
}

pub fn order_models_for(
    policy: &SavingPolicy,
    target: Target,
    models: &[ModelSpec],
) -> Vec<ModelSpec> {
    let mut ordered = models.to_vec();
    if let Some(label) = target_label(policy, target) {
        ordered.sort_by_key(|model| !model.matches_label(label));
    }
    ordered
}
