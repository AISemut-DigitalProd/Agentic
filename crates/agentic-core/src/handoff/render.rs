use super::state::HandoffState;

const NONE_DONE: &str = "- (none yet)";
const NOTHING_LEFT: &str = "- Complete final verification then call done";

impl HandoffState {
    pub fn to_prompt(&self) -> String {
        let done = checklist(&self.completed_milestones, "- [x] ", NONE_DONE);
        let remaining = checklist(&self.remaining_milestones, "- [ ] ", NOTHING_LEFT);
        format!(
            "=== AUTO-CONTINUATION HANDOFF (Job #{}) ===\nHandoff reason: {}\nOriginal goal (originalGoal): {}\nCurrent URL (currentUrl): {}\n\nCompleted milestones:\n{done}\n\nLatest state summary:\n{}\n\nNext exact action (nextExactAction):\n{}\n\nRemaining milestones:\n{remaining}\n\nINSTRUCTIONS: Do not repeat completed work. Continue directly from the last point on the already-open page.",
            self.cycle_index,
            self.reason,
            self.original_goal,
            self.current_url,
            self.current_state_summary,
            self.next_exact_action,
        )
    }

    pub fn prompt_block(&self) -> String {
        format!(
            "\n\n=== HANDOFF CONTEXT FROM THE PREVIOUS JOB ===\n- Original goal: {}\n- Latest state summary: {}\n- Next exact action: {}\n(Do not repeat milestones already marked ✓; continue executing directly.)",
            self.original_goal, self.current_state_summary, self.next_exact_action
        )
    }
}

fn checklist(items: &[String], prefix: &str, empty: &str) -> String {
    if items.is_empty() {
        return empty.to_string();
    }
    items
        .iter()
        .map(|item| format!("{prefix}{item}"))
        .collect::<Vec<_>>()
        .join("\n")
}
