use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use super::clock::ClockPort;
use super::expr::{Schedule, parse_schedule};
use super::job::{ScheduledJob, WorkflowEdge, WorkflowStep, next_job_id};
use crate::estop::EmergencyStop;
use crate::settings::write_private;

pub const EMPTY_PROMPT_ERROR: &str = "Schedule prompt cannot be empty.";
const EMPTY_TASK_ERROR: &str = "Enter a prompt or add at least one workflow step.";
const FALLBACK_SCHEDULE: Schedule = Schedule::Every(3_600);

#[derive(Clone)]
pub struct Scheduler {
    path: PathBuf,
    clock: Arc<dyn ClockPort>,
    estop: Option<EmergencyStop>,
}

impl Scheduler {
    pub fn new(path: PathBuf, clock: Arc<dyn ClockPort>) -> Self {
        Self {
            path,
            clock,
            estop: None,
        }
    }

    pub fn with_estop(mut self, estop: EmergencyStop) -> Self {
        self.estop = Some(estop);
        self
    }

    pub fn now_unix(&self) -> u64 {
        self.clock.now_unix()
    }

    pub fn list(&self) -> Vec<ScheduledJob> {
        fs::read_to_string(&self.path)
            .ok()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default()
    }

    pub fn add(&self, expr: &str, prompt: &str) -> Result<ScheduledJob, String> {
        let schedule = parse_schedule(expr)?;
        let prompt = prompt.trim();
        if prompt.is_empty() {
            return Err(EMPTY_PROMPT_ERROR.into());
        }
        let mut jobs = self.list();
        let job = ScheduledJob {
            id: next_job_id(&jobs),
            expr: expr.trim().to_string(),
            prompt: prompt.to_string(),
            enabled: true,
            last_run_at: 0,
            next_run_at: schedule.next_after(self.now_unix(), self.clock.utc_offset_secs()),
            ..ScheduledJob::default()
        };
        jobs.push(job.clone());
        self.save(&jobs)?;
        Ok(job)
    }

    pub fn find(&self, id: &str) -> Option<ScheduledJob> {
        self.list().into_iter().find(|job| job.id == id)
    }

    pub fn add_with_workflow(
        &self,
        expr: &str,
        name: &str,
        start_url: &str,
        prompt: &str,
        workflow: Vec<WorkflowStep>,
        edges: Vec<WorkflowEdge>,
    ) -> Result<ScheduledJob, String> {
        let schedule = parse_schedule(expr)?;
        let prompt = prompt.trim();
        let workflow = normalize_steps(workflow);
        let edges = normalize_edges(&workflow, edges);
        if prompt.is_empty() && workflow.is_empty() {
            return Err(EMPTY_TASK_ERROR.into());
        }
        let mut jobs = self.list();
        let job = ScheduledJob {
            id: next_job_id(&jobs),
            expr: expr.trim().to_string(),
            name: name.trim().to_string(),
            start_url: start_url.trim().to_string(),
            prompt: prompt.to_string(),
            workflow,
            edges,
            enabled: true,
            last_run_at: 0,
            next_run_at: schedule.next_after(self.now_unix(), self.clock.utc_offset_secs()),
            ..ScheduledJob::default()
        };
        jobs.push(job.clone());
        self.save(&jobs)?;
        Ok(job)
    }

    pub fn update_job(
        &self,
        id: &str,
        expr: &str,
        name: &str,
        start_url: &str,
        prompt: &str,
        workflow: Vec<WorkflowStep>,
        edges: Vec<WorkflowEdge>,
    ) -> Result<ScheduledJob, String> {
        let schedule = parse_schedule(expr)?;
        let prompt = prompt.trim();
        let workflow = normalize_steps(workflow);
        let edges = normalize_edges(&workflow, edges);
        if prompt.is_empty() && workflow.is_empty() {
            return Err(EMPTY_TASK_ERROR.into());
        }
        let mut jobs = self.list();
        let Some(job) = jobs.iter_mut().find(|job| job.id == id) else {
            return Err("Schedule not found.".into());
        };
        job.expr = expr.trim().to_string();
        job.name = name.trim().to_string();
        job.start_url = start_url.trim().to_string();
        job.prompt = prompt.to_string();
        job.workflow = workflow;
        job.edges = edges;
        if job.enabled {
            job.next_run_at = schedule.next_after(self.now_unix(), self.clock.utc_offset_secs());
        }
        let updated = job.clone();
        self.save(&jobs)?;
        Ok(updated)
    }

    pub(super) fn first_run_at(&self, schedule: Schedule) -> u64 {
        schedule.next_after(self.now_unix(), self.clock.utc_offset_secs())
    }

    pub fn remove(&self, id: &str) -> bool {
        let mut jobs = self.list();
        let before = jobs.len();
        jobs.retain(|job| job.id != id);
        jobs.len() != before && self.save(&jobs).is_ok()
    }

    pub fn set_enabled(&self, id: &str, enabled: bool) -> bool {
        let mut jobs = self.list();
        let Some(job) = jobs.iter_mut().find(|job| job.id == id) else {
            return false;
        };
        job.enabled = enabled;
        if enabled && let Ok(schedule) = parse_schedule(&job.expr) {
            job.next_run_at = self.first_run_at(schedule);
        }
        self.save(&jobs).is_ok()
    }

    pub fn pop_due(&self) -> Option<ScheduledJob> {
        if self.estop.as_ref().is_some_and(EmergencyStop::is_engaged) {
            return None;
        }
        let now = self.now_unix();
        let offset = self.clock.utc_offset_secs();
        let mut jobs = self.list();
        let job = jobs
            .iter_mut()
            .find(|job| job.enabled && now >= job.next_run_at)?;
        let schedule = parse_schedule(&job.expr).unwrap_or(FALLBACK_SCHEDULE);
        job.last_run_at = now;
        job.next_run_at = schedule.next_after(now, offset);
        let picked = job.clone();
        self.save(&jobs).ok()?;
        Some(picked)
    }

    pub(super) fn save(&self, jobs: &[ScheduledJob]) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        let json = serde_json::to_string_pretty(jobs).map_err(|error| error.to_string())?;
        write_private(&self.path, &json).map_err(|error| error.to_string())
    }
}

fn normalize_steps(steps: Vec<WorkflowStep>) -> Vec<WorkflowStep> {
    steps
        .into_iter()
        .enumerate()
        .map(|(idx, s)| WorkflowStep {
            id: if s.id.trim().is_empty() {
                format!("n{}", idx + 1)
            } else {
                s.id.trim().to_string()
            },
            action: s.action.trim().to_string(),
            label: s.label.trim().to_string(),
            target: s.target.trim().to_string(),
            value: s.value.trim().to_string(),
            note: s.note.trim().to_string(),
            x: s.x,
            y: s.y,
        })
        .filter(|s| {
            !s.action.is_empty()
                && (s.action == "pause_user"
                    || s.action == "notify"
                    || !s.label.is_empty()
                    || !s.target.is_empty()
                    || !s.value.is_empty()
                    || !s.note.is_empty())
        })
        .collect()
}

fn normalize_edges(steps: &[WorkflowStep], edges: Vec<WorkflowEdge>) -> Vec<WorkflowEdge> {
    let valid_ids: std::collections::HashSet<&str> =
        steps.iter().map(|s| s.id.as_str()).collect();
    edges
        .into_iter()
        .enumerate()
        .filter_map(|(i, e)| {
            let from = e.from.trim().to_string();
            let to = e.to.trim().to_string();
            if from.is_empty()
                || to.is_empty()
                || from == to
                || !valid_ids.contains(from.as_str())
                || !valid_ids.contains(to.as_str())
            {
                return None;
            }
            let branch = match e.branch.trim() {
                "true" | "false" | "error" => e.branch.trim().to_string(),
                _ => "next".to_string(),
            };
            Some(WorkflowEdge {
                id: if e.id.trim().is_empty() {
                    format!("e{}", i + 1)
                } else {
                    e.id.trim().to_string()
                },
                from,
                to,
                branch,
            })
        })
        .collect()
}
