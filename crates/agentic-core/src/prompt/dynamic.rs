use crate::agent::{Milestone, MilestoneStatus};

pub const NEAR_LIMIT_STEPS: u32 = 3;
const NO_STEP_LIMIT: u32 = 0;
const UNLIMITED: &str = "∞";
const EMPTY_URL: &str = "(empty)";
const NO_MILESTONES: &str = "\n- Persistent Milestones: (none — create them with the \"plan\" action only for multi-step tasks; answer simple requests directly)";
const RUNTIME_NOTE_HEADER: &str = "=== RUNTIME NOTE (NOT A USER MESSAGE) ===";
const NEAR_LIMIT_BLOCK: &str = "\n\n=== CYCLE LIMIT WARNING (isNearLimit = TRUE) ===\nThe step budget or context capacity is almost full.\n1. If you can finish in your next reply, finish now with the deliverable and say what is missing.\n2. If substantial work remains, call need_continuation instead of a partial answer:\n{\"action\":\"need_continuation\",\"status\":\"NEED_CONTINUATION\",\"current_url\":\"<current URL>\",\"completed_milestones\":[...],\"current_state_summary\":\"<detailed current state>\",\"next_exact_action\":\"<specific next action>\",\"remaining_milestones\":[...]}\nThe orchestrator then opens a continuation job with a clean context.";

pub struct PromptContext<'a> {
    pub base_prompt: &'a str,
    pub current_url: &'a str,
    pub current_time: &'a str,
    pub current_step: u32,
    pub soft_step_limit: u32,
    pub cycle: u32,
    pub milestones: &'a [Milestone],
    pub handoff_block: &'a str,
    pub extra_context: &'a str,
    pub near_token_limit: bool,
}

pub fn build_agent_system_prompt(ctx: &PromptContext<'_>) -> String {
    let mut out = String::from(ctx.base_prompt);
    push_extra(&mut out, ctx.extra_context);
    out.push_str(&volatile_state(ctx));
    out
}

pub fn build_stable_system_prompt(base_prompt: &str, stable_extra: &str) -> String {
    let mut out = String::from(base_prompt);
    push_extra(&mut out, stable_extra);
    out
}

pub fn build_runtime_note(ctx: &PromptContext<'_>) -> String {
    let mut out = String::from(RUNTIME_NOTE_HEADER);
    push_extra(&mut out, ctx.extra_context);
    out.push_str(&volatile_state(ctx));
    out
}

fn push_extra(out: &mut String, extra: &str) {
    if !extra.trim().is_empty() {
        out.push_str("\n\n");
        out.push_str(extra.trim());
    }
}

fn volatile_state(ctx: &PromptContext<'_>) -> String {
    let mut out = runtime_state(ctx);
    out.push_str(&milestone_lines(ctx.milestones));
    out.push_str(ctx.handoff_block);
    if is_near_limit(ctx) {
        out.push_str(NEAR_LIMIT_BLOCK);
    }
    out
}

pub fn is_near_limit(ctx: &PromptContext<'_>) -> bool {
    let near_steps = ctx.soft_step_limit > NO_STEP_LIMIT
        && ctx.current_step >= ctx.soft_step_limit.saturating_sub(NEAR_LIMIT_STEPS);
    near_steps || ctx.near_token_limit
}

fn runtime_state(ctx: &PromptContext<'_>) -> String {
    let limit = if ctx.soft_step_limit == NO_STEP_LIMIT {
        UNLIMITED.to_string()
    } else {
        ctx.soft_step_limit.to_string()
    };
    let url = if ctx.current_url.is_empty() {
        EMPTY_URL
    } else {
        ctx.current_url
    };
    let mut out = format!(
        "\n\n=== RUNTIME STATE ===\n- Active Job/Cycle: #{}\n- Step progress this cycle: {}/{limit}\n- Active URL: {url}",
        ctx.cycle.max(1),
        ctx.current_step
    );
    if !ctx.current_time.is_empty() {
        out.push_str(&format!(
            "\n- Current local date/time: {}",
            ctx.current_time
        ));
    }
    out
}

fn milestone_lines(milestones: &[Milestone]) -> String {
    if milestones.is_empty() {
        return NO_MILESTONES.to_string();
    }
    let mut out = String::from("\n- Persistent Milestones:");
    for (index, milestone) in milestones.iter().enumerate() {
        let mark = mark(&milestone.status);
        let status = milestone.status.as_str();
        out.push_str(&format!(
            "\n  {index}. [{mark}] {} ({status})",
            milestone.title
        ));
        if !milestone.note.is_empty() {
            out.push_str(&format!(" — {}", milestone.note));
        }
    }
    out
}

fn mark(status: &MilestoneStatus) -> &'static str {
    match status {
        MilestoneStatus::Done => "✓",
        MilestoneStatus::InProgress => "●",
        MilestoneStatus::Failed => "✕",
        MilestoneStatus::Pending => "○",
    }
}
