use serde::{Deserialize, Serialize};

pub const JOB_ID_PREFIX: &str = "job-";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobKind {
    #[default]
    Prompt,
    Script,
    Skill,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeliveryTarget {
    pub platform: String,
    pub chat: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowStep {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub action: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub target: String,
    #[serde(default)]
    pub value: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub x: Option<f64>,
    #[serde(default)]
    pub y: Option<f64>,
}

impl Eq for WorkflowStep {}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowEdge {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub from: String,
    #[serde(default)]
    pub to: String,
    #[serde(default = "default_branch")]
    pub branch: String,
}

fn default_branch() -> String {
    "next".to_string()
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ScheduledJob {
    pub id: String,
    pub expr: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub start_url: String,
    pub prompt: String,
    #[serde(default)]
    pub workflow: Vec<WorkflowStep>,
    #[serde(default)]
    pub edges: Vec<WorkflowEdge>,
    #[serde(default = "enabled_by_default")]
    pub enabled: bool,
    #[serde(default)]
    pub last_run_at: u64,
    #[serde(default)]
    pub next_run_at: u64,
    #[serde(default)]
    pub kind: JobKind,
    #[serde(default)]
    pub language: String,
    #[serde(default)]
    pub payload: String,
    #[serde(default)]
    pub delivery: Option<DeliveryTarget>,
}

impl ScheduledJob {
    pub fn display_title(&self) -> String {
        if !self.name.trim().is_empty() {
            return self.name.trim().to_string();
        }
        if !self.prompt.trim().is_empty() {
            return self.prompt.trim().to_string();
        }
        if !self.start_url.trim().is_empty() {
            return format!("Workflow: {}", self.start_url.trim());
        }
        format!("Schedule {}", self.id)
    }

    pub fn compile_agent_prompt(&self) -> String {
        if self.workflow.is_empty() {
            return self.prompt.clone();
        }
        let mut lines = Vec::new();
        lines.push(format!(
            "Execute scheduled workflow: {}",
            self.display_title()
        ));
        if !self.start_url.trim().is_empty() {
            lines.push(format!("Start URL: {}", self.start_url.trim()));
        }
        if self.edges.is_empty() {
            lines.push(
                "Run each step strictly in order and verify page state after every step:"
                    .to_string(),
            );
            for (idx, step) in self.workflow.iter().enumerate() {
                lines.push(format!("{}. {}", idx + 1, format_step(step)));
            }
        } else {
            lines.push(
                "Follow this workflow graph strictly, evaluating every IF/condition branch and verifying page state after every node:"
                    .to_string(),
            );
            for (idx, step) in self.workflow.iter().enumerate() {
                let node_id = if step.id.trim().is_empty() {
                    format!("n{}", idx + 1)
                } else {
                    step.id.trim().to_string()
                };
                let mut outgoing = Vec::new();
                for edge in self.edges.iter().filter(|e| e.from.trim() == node_id) {
                    let target_label = self
                        .workflow
                        .iter()
                        .position(|s| s.id.trim() == edge.to.trim())
                        .map(|p| {
                            let st = &self.workflow[p];
                            let title = if !st.label.trim().is_empty() {
                                st.label.trim()
                            } else if !st.target.trim().is_empty() {
                                st.target.trim()
                            } else {
                                st.action.trim()
                            };
                            format!("[{}: {}]", edge.to.trim(), title)
                        })
                        .unwrap_or_else(|| format!("[{}]", edge.to.trim()));
                    let br = match edge.branch.trim() {
                        "true" => "if TRUE -> ",
                        "false" => "if FALSE -> ",
                        "error" => "on ERROR -> ",
                        _ => "then -> ",
                    };
                    outgoing.push(format!("{br}{target_label}"));
                }
                let next_suffix = if outgoing.is_empty() {
                    String::new()
                } else {
                    format!(" || {}", outgoing.join("; "))
                };
                lines.push(format!("{}. [{}] {}{}", idx + 1, node_id, format_step(step), next_suffix));
            }
        }
        lines.push(
            "Safety rules: Reuse existing signed-in browser sessions for SSO login. If a password, OTP/MFA code, or CAPTCHA challenge appears, STOP and ask the user to complete it instead of guessing or bypassing. Verify the final result before reporting.".to_string(),
        );
        lines.push(
            "Live progress markers: Whenever you begin, complete, pause for the user, or fail a workflow node, include its exact tag in your update text using the format [WF:<nodeId>:running], [WF:<nodeId>:done], [WF:<nodeId>:paused], or [WF:<nodeId>:failed] followed by a short note.".to_string(),
        );
        if !self.prompt.trim().is_empty() {
            lines.push(format!("Additional instructions:\n{}", self.prompt.trim()));
        }
        lines.join("\n")
    }
}

fn format_step(step: &WorkflowStep) -> String {
    let action = match step.action.trim() {
        "open_url" => "Open URL",
        "sso_login" => "SSO Login",
        "condition" => "IF Condition",
        "pause_user" => "Pause & Ask User",
        "click" => "Click menu / button",
        "fill" => "Fill field",
        "select" => "Select option",
        "wait" => "Wait",
        "press" => "Press key",
        "assert_text" => "Verify text on page",
        "notify" => "Notify / Report",
        "prompt" => "Agent instruction",
        other if !other.is_empty() => other,
        _ => "Step",
    };
    let mut parts = vec![format!("[{action}]")];
    if !step.label.trim().is_empty() {
        parts.push(format!("label: {}", step.label.trim()));
    }
    if !step.target.trim().is_empty() {
        parts.push(format!("target: {}", step.target.trim()));
    }
    if !step.value.trim().is_empty() {
        parts.push(format!("value: {}", step.value.trim()));
    }
    if !step.note.trim().is_empty() {
        parts.push(format!("note: {}", step.note.trim()));
    }
    parts.join(" | ")
}

fn enabled_by_default() -> bool {
    true
}

pub fn next_job_id(jobs: &[ScheduledJob]) -> String {
    let highest = jobs
        .iter()
        .filter_map(|job| job.id.strip_prefix(JOB_ID_PREFIX))
        .filter_map(|number| number.parse::<u64>().ok())
        .max()
        .unwrap_or_default();
    let mut number = highest.saturating_add(1).max(jobs.len() as u64 + 1);
    while jobs
        .iter()
        .any(|job| job.id == format!("{JOB_ID_PREFIX}{number}"))
    {
        number += 1;
    }
    format!("{JOB_ID_PREFIX}{number}")
}
