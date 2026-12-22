use super::expr::parse_schedule;
use super::job::{DeliveryTarget, JobKind, ScheduledJob, next_job_id};
use super::store::Scheduler;

pub const EMPTY_PAYLOAD_ERROR: &str = "Schedule script or skill cannot be empty.";
pub const MISSING_LANGUAGE_ERROR: &str = "Script schedule needs a language.";
pub const PROMPT_KIND_ERROR: &str = "Use add for prompt schedules.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoLlmJob {
    pub kind: JobKind,
    pub language: String,
    pub payload: String,
    pub delivery: Option<DeliveryTarget>,
}

impl Scheduler {
    pub fn add_no_llm(&self, expr: &str, spec: NoLlmJob) -> Result<ScheduledJob, String> {
        let schedule = parse_schedule(expr)?;
        validate(&spec)?;
        let mut jobs = self.list();
        let job = ScheduledJob {
            id: next_job_id(&jobs),
            expr: expr.trim().to_string(),
            enabled: true,
            next_run_at: self.first_run_at(schedule),
            kind: spec.kind,
            language: spec.language.trim().to_string(),
            payload: spec.payload.trim().to_string(),
            delivery: spec.delivery,
            ..ScheduledJob::default()
        };
        jobs.push(job.clone());
        self.save(&jobs)?;
        Ok(job)
    }
}

fn validate(spec: &NoLlmJob) -> Result<(), String> {
    if spec.kind == JobKind::Prompt {
        return Err(PROMPT_KIND_ERROR.into());
    }
    if spec.payload.trim().is_empty() {
        return Err(EMPTY_PAYLOAD_ERROR.into());
    }
    if spec.kind == JobKind::Script && spec.language.trim().is_empty() {
        return Err(MISSING_LANGUAGE_ERROR.into());
    }
    Ok(())
}
