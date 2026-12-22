use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::Sender;

use tokio::runtime::Handle;
use tokio::sync::Semaphore;

use super::brief::{DelegateBrief, worker_messages, worker_report};
use super::card_ref::CardRef;
use super::directive::worker_pool;
use super::worker::WorkerPort;
use crate::agent::CompletionEvent;
use crate::llm::ModelSpec;
use crate::settings::AgentSettings;

pub const MAX_ACTIVE_WORKERS: usize = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DelegateOutcome {
    pub run: u64,
    pub call_id: Option<String>,
    pub report: String,
    pub card: Option<CardRef>,
}

#[derive(Clone)]
pub struct DelegateRunner {
    pub port: Arc<dyn WorkerPort>,
    pub settings: AgentSettings,
    pub handle: Handle,
    pub completions: Sender<CompletionEvent>,
    gate: Arc<Semaphore>,
    rr: Arc<AtomicUsize>,
}

impl DelegateRunner {
    pub fn new(
        port: Arc<dyn WorkerPort>,
        settings: AgentSettings,
        handle: Handle,
        completions: Sender<CompletionEvent>,
    ) -> Self {
        Self {
            port,
            settings,
            handle,
            completions,
            gate: Arc::new(Semaphore::new(MAX_ACTIVE_WORKERS)),
            rr: Arc::new(AtomicUsize::new(0)),
        }
    }

    pub fn pool_for(&self, brief: &DelegateBrief) -> Vec<ModelSpec> {
        let rr = self.rr.fetch_add(1, Ordering::Relaxed);
        worker_pool(&self.settings, brief.worker.as_deref(), rr)
    }

    pub fn spawn(
        &self,
        run: u64,
        call_id: Option<String>,
        brief: DelegateBrief,
        models: Vec<ModelSpec>,
    ) {
        let port = self.port.clone();
        let gate = self.gate.clone();
        let completions = self.completions.clone();
        self.handle.spawn(async move {
            let Ok(_permit) = gate.acquire_owned().await else {
                return;
            };
            let extracted = match brief.url.is_empty() {
                true => None,
                false => port.extract(&brief.url).await.ok(),
            };
            let messages = worker_messages(&brief, extracted.as_deref());
            let reply = port.run(models, messages).await;
            let report = worker_report(&brief.role, reply);
            let card = brief.card.clone();
            let outcome = DelegateOutcome {
                run,
                call_id,
                report,
                card,
            };
            let _ = completions.send(CompletionEvent::Delegate(outcome));
        });
    }
}
