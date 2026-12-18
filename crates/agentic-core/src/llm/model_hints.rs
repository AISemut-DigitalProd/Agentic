use super::client::ChatRequest;
use super::switch_mode::SwitchMode;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModelHints {
    pub skip: Vec<String>,
    pub preferred: Option<String>,
}

pub fn apply_model_hints(request: &mut ChatRequest, hints: &ModelHints) {
    skip_bad_models(request, &hints.skip);
    if request.mode == SwitchMode::RoundRobin {
        return;
    }
    let Some(preferred) = &hints.preferred else {
        return;
    };
    let Some(position) = request.models.iter().position(|m| &m.label == preferred) else {
        return;
    };
    if position < request.priority_count.max(1) {
        let model = request.models.remove(position);
        request.models.insert(0, model);
    }
}

fn skip_bad_models(request: &mut ChatRequest, skip: &[String]) {
    let is_kept = |label: &String| !skip.contains(label);
    if !request.models.iter().any(|m| is_kept(&m.label)) {
        return;
    }
    let priority_end = request.priority_count.min(request.models.len());
    request.priority_count = request.models[..priority_end]
        .iter()
        .filter(|m| is_kept(&m.label))
        .count();
    request.models.retain(|m| is_kept(&m.label));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::llm::ModelSpec;

    fn request(labels: &[&str], priority_count: usize) -> ChatRequest {
        ChatRequest {
            models: labels
                .iter()
                .map(|label| ModelSpec {
                    label: (*label).to_string(),
                    ..ModelSpec::default()
                })
                .collect(),
            priority_count,
            ..ChatRequest::default()
        }
    }

    fn labels(request: &ChatRequest) -> Vec<&str> {
        request.models.iter().map(|m| m.label.as_str()).collect()
    }

    #[test]
    fn bad_models_are_skipped_and_preferred_moves_first() {
        let mut req = request(&["a", "b", "c"], 3);
        let hints = ModelHints {
            skip: vec!["a".into()],
            preferred: Some("c".into()),
        };
        apply_model_hints(&mut req, &hints);
        assert_eq!(labels(&req), ["c", "b"]);
        assert_eq!(req.priority_count, 2);
    }

    #[test]
    fn all_bad_keeps_every_model() {
        let mut req = request(&["a", "b"], 1);
        let hints = ModelHints {
            skip: vec!["a".into(), "b".into()],
            preferred: None,
        };
        apply_model_hints(&mut req, &hints);
        assert_eq!(labels(&req), ["a", "b"]);
    }
}
