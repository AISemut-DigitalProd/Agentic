use serde_json::Value;

use super::completion::ActionOutcome;
use super::milestones::{Milestone, MilestoneStatus};
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::ui_text;

pub const NOTE_CHARS: usize = 280;
pub const MAX_SCRATCHPAD: usize = 16;

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn plan(&mut self, action: &Value) -> ActionOutcome {
        let steps: Vec<String> = action
            .get("milestones")
            .or_else(|| action.get("steps"))
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(|s| s.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        let success = action["success"].as_str().unwrap_or_default();
        self.state.milestones = steps
            .iter()
            .enumerate()
            .map(|(i, title)| Milestone::new(title.clone(), first_in_progress(i)))
            .collect();
        let count = steps.len();
        let count_text = count.to_string();
        let steps_text = steps.join(" → ");
        self.ui.log(&ui_text::render(
            ui_text::PLAN_LOG,
            &[("count", &count_text), ("steps", &steps_text)],
        ));
        ActionOutcome::Continue {
            observation: format!(
                "Plan ({count} milestones) saved. Success criteria: {success}. Start milestone 0 and update it via milestone_update when done."
            ),
        }
    }

    pub(super) fn milestone_update(&mut self, action: &Value) -> ActionOutcome {
        let status = MilestoneStatus::from_str_loose(action["status"].as_str().unwrap_or("done"));
        let note = action["note"].as_str().unwrap_or_default();
        let index = action["index"].as_u64().map(|n| n as usize).or_else(|| {
            let wanted = action["title"].as_str()?.to_ascii_lowercase();
            self.state
                .milestones
                .iter()
                .position(|m| m.title.to_ascii_lowercase().contains(&wanted))
        });
        let Some((i, milestone)) =
            index.and_then(|i| self.state.milestones.get_mut(i).map(|m| (i, m)))
        else {
            return ActionOutcome::Continue {
                observation: "ok: milestone_update".into(),
            };
        };
        milestone.status = status;
        if !note.is_empty() {
            milestone.note = note.to_string();
        }
        let title = milestone.title.clone();
        if status == MilestoneStatus::Done {
            self.start_next_pending();
        }
        let summary = format!("Milestone {} [{}]: {title}", i + 1, status.as_str());
        self.state.last_summary = summary.clone();
        self.ui.log(&ui_text::render(
            ui_text::MILESTONE_LOG,
            &[("summary", &summary)],
        ));
        ActionOutcome::Continue {
            observation: format!("ok: {summary}"),
        }
    }

    pub(super) fn todo(&mut self, action: &Value) -> ActionOutcome {
        let observation = match action["op"].as_str().unwrap_or("list") {
            "add" => {
                let text = action["text"]
                    .as_str()
                    .unwrap_or_default()
                    .trim()
                    .to_string();
                if text.is_empty() {
                    "ok: todo".to_string()
                } else {
                    let milestone = Milestone::new(text.clone(), MilestoneStatus::Pending);
                    self.state.milestones.push(milestone);
                    format!("Todo added: {text}")
                }
            }
            "done" => {
                let index = action["index"].as_u64().unwrap_or_default() as usize;
                match self.state.milestones.get_mut(index) {
                    Some(milestone) => {
                        milestone.status = MilestoneStatus::Done;
                        format!("Todo #{index} completed: {}", milestone.title)
                    }
                    None => format!("Todo #{index} not found."),
                }
            }
            _ => self.todo_list(),
        };
        ActionOutcome::Continue { observation }
    }

    pub(super) fn note(&mut self, action: &Value) -> ActionOutcome {
        let fact = action["fact"]
            .as_str()
            .or_else(|| action["text"].as_str())
            .unwrap_or_default()
            .trim();
        if fact.is_empty() {
            return ActionOutcome::Continue {
                observation: "ok: note".into(),
            };
        }
        let clean: String = fact.chars().take(NOTE_CHARS).collect();
        if !self.state.scratchpad.contains(&clean) {
            if self.state.scratchpad.len() >= MAX_SCRATCHPAD {
                self.state.scratchpad.remove(0);
            }
            self.state.scratchpad.push(clean.clone());
        }
        self.ui
            .log(&ui_text::render(ui_text::NOTE_LOG, &[("text", &clean)]));
        let count = self.state.scratchpad.len();
        ActionOutcome::Continue {
            observation: format!("Saved to working memory ({count} facts). Continue next action."),
        }
    }

    fn todo_list(&self) -> String {
        if self.state.milestones.is_empty() {
            return "Todo list is empty.".into();
        }
        self.state
            .milestones
            .iter()
            .enumerate()
            .map(|(i, m)| format!("[{i}] {:?} {}", m.status, m.title))
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub(super) fn start_next_pending(&mut self) {
        if let Some(next) = self
            .state
            .milestones
            .iter_mut()
            .find(|m| m.status == MilestoneStatus::Pending)
        {
            next.status = MilestoneStatus::InProgress;
        }
    }
}

fn first_in_progress(index: usize) -> MilestoneStatus {
    if index == 0 {
        MilestoneStatus::InProgress
    } else {
        MilestoneStatus::Pending
    }
}
