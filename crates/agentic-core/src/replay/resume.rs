use serde_json::json;

use super::irreversible::irreversible_steps;
use super::store::ReplayStore;
use super::types::{IrreversibleAction, StepRecord, action_name};
use crate::checkpoint::RunCheckpoint;

const HISTORY_OBSERVATION_CHARS: usize = 300;
const HISTORY_HEADER: &str =
    "You are continuing an earlier run from a chosen step. Steps already done:";
const INSTRUCTION_HEADER: &str = "New instruction from the user:";
const CURRENT_URL_HEADER: &str = "Page at that step:";
const TITLE_ELLIPSIS: char = '…';
const LEGACY_DEFAULT_INSTRUCTION: &str = "Continue the task from this step.";
const RESUMED_RUN_TITLE: &str = "Lanjutan run sebelumnya";
pub const DEFAULT_RESUME_INSTRUCTION: &str = "Lanjutkan tugas dari langkah ini.";

#[derive(Debug, Clone, PartialEq)]
pub struct ResumePlan {
    pub checkpoint: RunCheckpoint,
    pub url: Option<String>,
    pub replayed_irreversible: Vec<IrreversibleAction>,
}

pub fn resume_from_step(
    store: &ReplayStore,
    run_id: &str,
    step: u32,
    instruction: &str,
    now: u64,
) -> Option<ResumePlan> {
    let steps = store.steps(run_id);
    let kept: Vec<&StepRecord> = steps.iter().filter(|s| s.index <= step).collect();
    let anchor = kept.last().filter(|last| last.index == step)?;
    let url = Some(anchor.url.clone()).filter(|url| !url.is_empty());
    let prompt = continuation_prompt(&kept, url.as_deref(), instruction);
    Some(ResumePlan {
        checkpoint: RunCheckpoint {
            task: instruction.to_string(),
            step,
            messages: vec![json!({"role": "user", "content": prompt})],
            pending: None,
            done: false,
            at: now,
        },
        url,
        replayed_irreversible: irreversible_steps(&steps, 1)
            .into_iter()
            .filter(|action| action.step <= step)
            .collect(),
    })
}

fn continuation_prompt(steps: &[&StepRecord], url: Option<&str>, instruction: &str) -> String {
    let history = steps
        .iter()
        .map(|record| {
            let observation: String = record
                .observation
                .chars()
                .take(HISTORY_OBSERVATION_CHARS)
                .collect();
            format!(
                "{}. {} {} -> {}",
                record.index,
                action_name(&record.action),
                record.action,
                observation
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let location = url.map_or_else(String::new, |url| format!("{CURRENT_URL_HEADER} {url}\n"));
    format!("{HISTORY_HEADER}\n{history}\n{location}{INSTRUCTION_HEADER} {instruction}")
}

pub fn resume_instruction(prompt: &str) -> Option<&str> {
    if !prompt.starts_with(HISTORY_HEADER) {
        return None;
    }
    let (_, instruction) = prompt.rsplit_once(INSTRUCTION_HEADER)?;
    let instruction = instruction.trim();
    let is_default =
        [DEFAULT_RESUME_INSTRUCTION, LEGACY_DEFAULT_INSTRUCTION].contains(&instruction);
    Some(if is_default {
        RESUMED_RUN_TITLE
    } else {
        instruction
    })
}

pub fn is_resume_title(title: &str) -> bool {
    let stem = title.trim_end_matches(TITLE_ELLIPSIS);
    !stem.is_empty() && HISTORY_HEADER.starts_with(stem)
}
