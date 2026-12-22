use serde_json::{Value, json};

use super::options::TrajectoryOptions;
use crate::approval::{host_of_url, is_sensitive_host};
use crate::replay::{StepRecord, action_name};
use crate::skills::scrub_for_export;

pub(super) fn step_is_private(step: &StepRecord, options: &TrajectoryOptions) -> bool {
    if step.irreversible.is_some() {
        return true;
    }
    let host = host_of_url(&step.url);
    !host.is_empty() && (is_sensitive_host(&host) || options.account_sites.is_listed(&host))
}

pub(super) fn replay_entries(steps: &[StepRecord], options: &TrajectoryOptions) -> Vec<Value> {
    steps
        .iter()
        .map(|step| replay_entry(step, options))
        .collect()
}

fn replay_entry(step: &StepRecord, options: &TrajectoryOptions) -> Value {
    let private = step_is_private(step, options);
    let observation = if private {
        String::new()
    } else {
        scrub_for_export(&step.observation)
    };
    json!({
        "index": step.index,
        "action": action_name(&step.action),
        "url": scrub_for_export(&step.url),
        "observation": observation,
        "withheld": private,
    })
}
