use super::agent_settings::AgentSettings;
use crate::llm::ModelSpec;

pub const SINGLE_MODE: &str = "single";
pub const ORCHESTRATOR_MODE: &str = "orchestrator";

pub fn normalize_orchestration_mode(raw: &str) -> &'static str {
    if raw.trim().eq_ignore_ascii_case(ORCHESTRATOR_MODE) {
        ORCHESTRATOR_MODE
    } else {
        SINGLE_MODE
    }
}

impl AgentSettings {
    pub fn orchestration_enabled(&self) -> bool {
        normalize_orchestration_mode(&self.agent_orchestration_mode) == ORCHESTRATOR_MODE
    }

    pub fn orchestrator_models(&self) -> Vec<ModelSpec> {
        let mut out: Vec<ModelSpec> = Vec::with_capacity(self.models.len());
        if !self.agent_orchestrator_model.is_empty() {
            push_label(&mut out, &self.models, &self.agent_orchestrator_model);
        }
        for label in &self.agent_priority {
            push_label(&mut out, &self.models, label);
        }
        for model in &self.models {
            push_unique(&mut out, model);
        }
        out
    }

    pub fn orchestrator_label(&self) -> String {
        self.orchestrator_models()
            .first()
            .map(|model| model.label.clone())
            .unwrap_or_default()
    }

    pub fn worker_models(&self, preferred: Option<&str>, rr_index: usize) -> Vec<ModelSpec> {
        let orchestrator = self.orchestrator_label();
        let mut pool: Vec<ModelSpec> = self
            .models
            .iter()
            .filter(|model| model.label != orchestrator)
            .cloned()
            .collect();
        if pool.is_empty() {
            return self.models.clone();
        }
        let rotation = rr_index % pool.len();
        pool.rotate_left(rotation);
        let preferred = preferred.map(str::trim).filter(|label| !label.is_empty());
        if let Some(position) =
            preferred.and_then(|label| pool.iter().position(|m| m.label == label))
        {
            let model = pool.remove(position);
            pool.insert(0, model);
        }
        if let Some(model) = self.models.iter().find(|model| model.label == orchestrator) {
            pool.push(model.clone());
        }
        pool
    }
}

fn push_label(out: &mut Vec<ModelSpec>, models: &[ModelSpec], label: &str) {
    if let Some(model) = models.iter().find(|model| model.label == label) {
        push_unique(out, model);
    }
}

fn push_unique(out: &mut Vec<ModelSpec>, model: &ModelSpec) {
    if !out.iter().any(|known| known.label == model.label) {
        out.push(model.clone());
    }
}
