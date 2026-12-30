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

use crate::drive::run_task;
use crate::runner::{RunFuture, TaskRunner};

const JOIN_ERROR: &str = "agent run panicked";

pub struct HeadlessRunner {
    yes: bool,
}

impl HeadlessRunner {
    pub fn new(yes: bool) -> Self {
        Self { yes }
    }

    async fn execute(&self, task: &str) -> Result<String, String> {
        let paths = AppPaths::from_env();
        let settings = load_settings(&paths);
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
        let stats = TokenStats::at(paths.token_stats_file());
        let client = Arc::new(
            LlmClient::new(http)
                .with_token_stats(stats)
                .with_key_pools(pools),
        );
        let bridge = LlmBridge::new(client, tokio::runtime::Handle::current(), template);
        bridge.set_saving_policy(saving_policy(&settings));
        let yes = self.yes;
        let task = task.to_string();
        tokio::task::spawn_blocking(move || run_task(bridge, &paths, &settings, yes, &task))
            .await
            .map_err(|_| JOIN_ERROR.to_string())?
    }
}

impl TaskRunner for HeadlessRunner {
    fn run<'a>(&'a self, task: &'a str) -> RunFuture<'a> {
        Box::pin(self.execute(task))
    }
}
