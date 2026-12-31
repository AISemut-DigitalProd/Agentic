use std::sync::Arc;

use agentic_core::agent::LlmBridge;
use agentic_core::llm::{
    CONNECT_TIMEOUT, KeyPoolSet, LlmClient, NO_MODELS_ERROR, configured_models, resolve_models,
};
use agentic_core::settings::{
    AppPaths, apply_saved_locale, chat_request_template, load_secrets, load_settings, saving_policy,
};
use agentic_core::tools::headless_tools;
use agentic_core::usage::TokenStats;

use crate::drive::run_task_probed;
use crate::resume_target::ResumeTarget;
use crate::run_options::RunOptions;
use crate::run_probe::RunProbe;
use crate::runner::{RunFuture, TaskRunner};
use crate::smart_setup::smart_approval;

const JOIN_ERROR: &str = "agent run panicked";

pub struct HeadlessRunner {
    yes: bool,
    model: Option<String>,
    max_steps: Option<u32>,
    plan: bool,
    stream: bool,
    resume: Option<ResumeTarget>,
    probe: Arc<RunProbe>,
}

impl HeadlessRunner {
    pub fn new(yes: bool) -> Self {
        Self {
            yes,
            model: None,
            max_steps: None,
            plan: false,
            stream: false,
            resume: None,
            probe: Arc::new(RunProbe::default()),
        }
    }

    pub fn probe(&self) -> Arc<RunProbe> {
        Arc::clone(&self.probe)
    }

    pub fn with_model(mut self, label: &str) -> Self {
        self.model = Some(label.to_string());
        self
    }

    pub fn with_max_steps(mut self, max_steps: Option<u32>) -> Self {
        self.max_steps = max_steps;
        self
    }

    pub fn with_plan_mode(mut self, plan: bool) -> Self {
        self.plan = plan;
        self
    }

    pub fn with_stream(mut self, stream: bool) -> Self {
        self.stream = stream;
        self
    }

    pub fn with_resume(mut self, resume: Option<ResumeTarget>) -> Self {
        self.resume = resume;
        self
    }

    async fn execute(&self, task: &str) -> Result<String, String> {
        let paths = AppPaths::from_env();
        let mut settings = load_settings(&paths);
        if let Some(label) = &self.model {
            settings
                .models
                .retain(|model| model.display_label() == label);
        }
        if let Some(max_steps) = self.max_steps {
            settings.agent_max_steps = max_steps;
        }
        apply_saved_locale(&settings);
        let configured = configured_models(settings.models.clone()).map_err(str::to_string)?;
        let http = reqwest::Client::builder()
            .connect_timeout(CONNECT_TIMEOUT)
            .build()
            .unwrap_or_default();
        let models = resolve_models(&http, configured).await;
        if models.is_empty() {
            return Err(NO_MODELS_ERROR.to_string());
        }
        let pools =
            KeyPoolSet::for_models(&settings.agent_key_pool, &load_secrets(&paths), &models);
        let template = chat_request_template(&settings, models, headless_tools());
        let handle = tokio::runtime::Handle::current();
        let stats = TokenStats::at(paths.token_stats_file());
        let client = Arc::new(
            LlmClient::new(http)
                .with_token_stats(stats)
                .with_key_pools(pools),
        );
        let smart = smart_approval(&settings, &client, &template, handle.clone());
        let bridge = LlmBridge::new(client, handle, template);
        bridge.set_saving_policy(saving_policy(&settings));
        let options = RunOptions {
            yes: self.yes,
            plan: self.plan,
            stream: self.stream,
            resume: self.resume.clone(),
            smart,
        };
        let task = task.to_string();
        let probe = self.probe();
        tokio::task::spawn_blocking(move || {
            run_task_probed(bridge, &paths, &settings, options, &task, &probe)
        })
        .await
        .map_err(|_| JOIN_ERROR.to_string())?
    }
}

impl TaskRunner for HeadlessRunner {
    fn run<'a>(&'a self, task: &'a str) -> RunFuture<'a> {
        Box::pin(self.execute(task))
    }
}
