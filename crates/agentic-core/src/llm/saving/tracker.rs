use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde::Serialize;

use super::decide::{Decision, Target};
use super::policy::{Price, SavingPolicy};

const PERCENT: f64 = 100.0;

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct SavingsReport {
    pub total_tasks: u64,
    pub local_tasks: u64,
    pub cheap_tasks: u64,
    pub diverted_input_tokens: u64,
    pub diverted_output_tokens: u64,
    pub baseline_cost_usd: f64,
    pub actual_cost_usd: f64,
    pub saved_cost_usd: f64,
    pub saved_percent: f64,
}

impl SavingsReport {
    pub fn diverted_tasks(&self) -> u64 {
        self.local_tasks + self.cheap_tasks
    }

    fn finished(mut self) -> Self {
        self.saved_cost_usd = self.baseline_cost_usd - self.actual_cost_usd;
        self.saved_percent = if self.baseline_cost_usd > 0.0 {
            self.saved_cost_usd / self.baseline_cost_usd * PERCENT
        } else {
            0.0
        };
        self
    }
}

#[derive(Debug, Clone, Default)]
pub struct SavingsTracker {
    state: Arc<Mutex<SavingsReport>>,
}

impl SavingsTracker {
    pub fn new() -> Self {
        Self::default()
    }

    fn lock(&self) -> MutexGuard<'_, SavingsReport> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn record(
        &self,
        policy: &SavingPolicy,
        decision: &Decision,
        input_tokens: u64,
        output_tokens: u64,
    ) {
        let actual_price = match decision.target {
            Target::Main => policy.main_price,
            Target::Cheap => policy.cheap_price,
            Target::Local => Price::FREE,
        };
        let mut state = self.lock();
        state.total_tasks += 1;
        state.baseline_cost_usd += policy.main_price.cost_usd(input_tokens, output_tokens);
        state.actual_cost_usd += actual_price.cost_usd(input_tokens, output_tokens);
        match decision.target {
            Target::Main => return,
            Target::Local => state.local_tasks += 1,
            Target::Cheap => state.cheap_tasks += 1,
        }
        state.diverted_input_tokens += input_tokens;
        state.diverted_output_tokens += output_tokens;
    }

    pub fn report(&self) -> SavingsReport {
        self.lock().clone().finished()
    }

    pub fn reset(&self) {
        *self.lock() = SavingsReport::default();
    }
}
