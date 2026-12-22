use std::sync::Arc;

use super::check::{WatchChecker, WatchResult};
use super::limits::{EMPTY_WATCH_URL, MISSING_TARGET, WATCH_PROMPT_PREFIX};
use super::parse::parse_condition;
use super::ports::NotifierPort;
use super::spec::{WatchSpec, WatchTarget};
use super::store::WatchStore;
use crate::scheduler::{ScheduledJob, Scheduler};

const NOTIFY_TITLE: &str = "Page watch triggered";
const UNKNOWN_WATCH: &str = "No watch with that id.";
const EVERY_SECONDS_EXPR: &str = "every:";

pub struct WatchRequest {
    pub url: String,
    pub selector: Option<String>,
    pub mark: Option<u32>,
    pub condition: String,
    pub interval_secs: u64,
}

#[derive(Clone)]
pub struct WatchService {
    scheduler: Scheduler,
    store: WatchStore,
    checker: WatchChecker,
    notifier: Arc<dyn NotifierPort>,
}

impl WatchService {
    pub fn new(
        scheduler: Scheduler,
        store: WatchStore,
        checker: WatchChecker,
        notifier: Arc<dyn NotifierPort>,
    ) -> Self {
        Self {
            scheduler,
            store,
            checker,
            notifier,
        }
    }

    pub fn create(&self, request: WatchRequest) -> Result<WatchSpec, String> {
        let url = request.url.trim().to_string();
        if url.is_empty() {
            return Err(EMPTY_WATCH_URL.into());
        }
        let target = target_of(&request)?;
        let condition = parse_condition(&request.condition)?;
        self.store.validate_new(request.interval_secs)?;
        let expr = format!("{EVERY_SECONDS_EXPR}{}s", request.interval_secs);
        let job = self
            .scheduler
            .add(&expr, &format!("{WATCH_PROMPT_PREFIX}{url}"))?;
        let spec = WatchSpec {
            id: job.id.clone(),
            url,
            target,
            condition,
            interval_secs: request.interval_secs,
            last_value: None,
        };
        if let Err(error) = self.store.insert(spec.clone()) {
            self.scheduler.remove(&job.id);
            return Err(error);
        }
        Ok(spec)
    }

    pub fn list(&self) -> Vec<WatchSpec> {
        self.store.list()
    }

    pub fn stop(&self, id: &str) -> Result<(), String> {
        let removed = self.store.remove(id);
        let unscheduled = self.scheduler.remove(id);
        if removed || unscheduled {
            return Ok(());
        }
        Err(UNKNOWN_WATCH.into())
    }

    pub fn run_due(&self, job: &ScheduledJob) -> Result<WatchResult, String> {
        let spec = self.store.get(&job.id).ok_or(UNKNOWN_WATCH)?;
        let result = self.checker.check(&spec)?;
        self.store.update_last_value(&spec.id, &result.value)?;
        if result.triggered {
            let body = format!(
                "{} ({}): {}",
                spec.url,
                spec.condition.describe(),
                result.value
            );
            self.notifier.notify(NOTIFY_TITLE, &body);
        }
        Ok(result)
    }
}

pub fn is_watch_job(job: &ScheduledJob) -> bool {
    job.prompt.starts_with(WATCH_PROMPT_PREFIX)
}

fn target_of(request: &WatchRequest) -> Result<WatchTarget, String> {
    if let Some(number) = request.mark {
        return Ok(WatchTarget::Mark(number));
    }
    let selector = request
        .selector
        .as_deref()
        .map(str::trim)
        .unwrap_or_default();
    if selector.is_empty() {
        return Err(MISSING_TARGET.into());
    }
    Ok(WatchTarget::Selector(selector.to_string()))
}
