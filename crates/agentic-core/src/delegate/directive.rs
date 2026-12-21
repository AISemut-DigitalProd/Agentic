use crate::llm::ModelSpec;
use crate::settings::AgentSettings;

pub fn worker_pool(settings: &AgentSettings, preferred: Option<&str>, rr: usize) -> Vec<ModelSpec> {
    if settings.orchestration_enabled() || preferred.is_some() {
        settings.worker_models(preferred, rr)
    } else {
        settings.models.clone()
    }
}

pub fn orchestration_directive(settings: &AgentSettings) -> Option<String> {
    if !settings.orchestration_enabled() {
        return None;
    }
    let orchestrator = settings.orchestrator_label();
    let workers: Vec<String> = settings
        .worker_models(None, 0)
        .iter()
        .filter(|model| model.label != orchestrator)
        .map(|model| model.label.clone())
        .collect();
    let worker_line = if workers.is_empty() {
        "(fallback: 1 model only)".to_string()
    } else {
        workers.join(", ")
    };
    Some(format!(
        "=== ORCHESTRATION MODE: ORCHESTRATOR + WORKERS ===\n\
         You are the orchestrator (model: {orchestrator}). Worker models: {worker_line}.\n\
         - PLAN: break the task into concrete milestones first (action \"plan\").\n\
         - DELEGATE: only heavy or independent subtasks that can run in parallel. Maximum 2 active workers; call delegate_task multiple times in one turn for truly independent subtasks. Do not delegate trivial single-tool-call steps.\n\
         - BRIEF: every delegate_task must have a specific goal, the right role (researcher | coder | analyst | reviewer), enough context (data/criteria/expected output format), and a url when relevant. Pick `worker` to match model strengths.\n\
         - SYNTHESIS: the orchestrator owns the final answer. Verify and reconcile worker results (check fact/number consistency), do not copy them raw; resolve conflicts and cite their sources.\n\
         - FALLBACK: if a worker fails/times out, retry once with clearer context or do the work yourself; do not wait indefinitely.\n\
         - REVIEW: before `done`, make sure every milestone is complete and verification evidence exists."
    ))
}
