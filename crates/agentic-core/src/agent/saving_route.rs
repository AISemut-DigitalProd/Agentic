use std::sync::{Arc, Mutex, PoisonError};

use serde_json::Value;

use crate::llm::{
    ChatReply, ChatRequest, Decision, MeminfoRam, RamMonitor, SavingPolicy, SavingsReport,
    SavingsTracker, Target, order_models_for, route_task, target_label,
};

const USER_ROLE: &str = "user";
const ROLE_KEY: &str = "role";
const CONTENT_KEY: &str = "content";
const TEXT_KEY: &str = "text";
const SAVING_PRIORITY_COUNT: usize = 1;

#[derive(Clone)]
pub(super) struct SavingHandle {
    policy: Arc<Mutex<SavingPolicy>>,
    tracker: SavingsTracker,
    ram: Arc<dyn RamMonitor>,
}

impl Default for SavingHandle {
    fn default() -> Self {
        Self {
            policy: Arc::new(Mutex::new(SavingPolicy {
                enabled: false,
                ..SavingPolicy::default()
            })),
            tracker: SavingsTracker::new(),
            ram: Arc::new(MeminfoRam),
        }
    }
}

pub(super) struct SavingRoute {
    policy: SavingPolicy,
    decision: Decision,
}

impl SavingHandle {
    pub(super) fn with_tracker(tracker: SavingsTracker) -> Self {
        Self {
            tracker,
            ..Self::default()
        }
    }

    pub(super) fn set_policy(&self, policy: SavingPolicy) {
        *self.policy.lock().unwrap_or_else(PoisonError::into_inner) = policy;
    }

    pub(super) fn report(&self) -> SavingsReport {
        self.tracker.report()
    }

    pub(super) fn route(&self, request: &mut ChatRequest) -> Option<SavingRoute> {
        let policy = self
            .policy
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        if !policy.enabled {
            return None;
        }
        let prompt = last_user_text(&request.messages);
        let decision = route_task(&policy, self.ram.as_ref(), &prompt);
        if decision.target != Target::Main {
            request.models = order_models_for(&policy, decision.target, &request.models);
            request.priority_count = SAVING_PRIORITY_COUNT;
        }
        Some(SavingRoute { policy, decision })
    }

    pub(super) fn record(&self, route: &SavingRoute, reply: &ChatReply) {
        let mut decision = route.decision;
        if !answered_by_target(&route.policy, &decision, reply) {
            decision.target = Target::Main;
        }
        self.tracker.record(
            &route.policy,
            &decision,
            reply.input_tokens,
            reply.output_tokens,
        );
    }
}

fn answered_by_target(policy: &SavingPolicy, decision: &Decision, reply: &ChatReply) -> bool {
    target_label(policy, decision.target).is_some_and(|label| label.trim() == reply.model.trim())
}

fn last_user_text(messages: &[Value]) -> String {
    messages
        .iter()
        .rev()
        .find(|message| message[ROLE_KEY] == USER_ROLE)
        .map(|message| content_text(&message[CONTENT_KEY]))
        .unwrap_or_default()
}

fn content_text(content: &Value) -> String {
    if let Some(text) = content.as_str() {
        return text.to_string();
    }
    content
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|part| part[TEXT_KEY].as_str())
        .collect::<Vec<_>>()
        .join("\n")
}
