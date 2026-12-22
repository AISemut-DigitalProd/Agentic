use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender};

use agentic_core::agent::{
    AgentRuntime, CodeRunner, CompletionEvent, Continuation, LlmBridge, McpRunner, MemoryEmbedder,
    PageAwareLlm, ScriptRunner,
};
use agentic_core::approval::Approvals;
use agentic_core::checkpoint::RunStore;
use agentic_core::cli_agents::{CliAgentRunner, set_cli_configs};
use agentic_core::files::FileTools;
use agentic_core::goals::{GoalBoard, GoalStore};
use agentic_core::hot_bookmarks::HotBookmarks;
use agentic_core::llm::LlmClient;
use agentic_core::mcp::oauth::TokenStore;
use agentic_core::mcp::{
    LlmSampler, McpConfig, McpHub, SamplingHandler, StdioPool, ensure_default_servers,
};
use agentic_core::memory::{EmbeddingConfig, MemoryStore};
use agentic_core::prompt::base_prompt;
use agentic_core::replay::ReplayStore;
use agentic_core::scheduler::Scheduler;
use agentic_core::settings::{
    AgentSettings, AppPaths, chat_request_template, home_dir, load_secrets,
};
use agentic_core::skills::SkillLibrary;
use agentic_core::tools::agent_tools;
use agentic_core::usage::{TokenStats, UsageListener};
use agentic_linux::audio::system_transcriber;
use agentic_linux::code::LinuxCodeSandbox;
use agentic_linux::script::LinuxScriptLauncher;
use tauri::{AppHandle, Manager};

use super::delegate_setup::delegate_runner;
use super::documents_setup::document_service;
use super::harness_setup::harness_setup;
use super::integrations_setup::{external_runner, fibo_runner};
use super::local_clock::local_clock;
use super::narration::Narration;
use super::panel_ui::{emit_log, emit_usage};
use super::shadow_setup::shadow_checkpoints;
use super::{HostRuntime, PageExecutor, PanelUi};
use crate::bridge::{CONTEXT_JS, WebviewBrowser};
use crate::state::AppState;
use crate::tabs::install_topic_labeler;

pub(super) fn build_runtime(
    app: &AppHandle,
    settings: &AgentSettings,
    http: reqwest::Client,
    models: Vec<agentic_core::llm::ModelSpec>,
    completions: Sender<CompletionEvent>,
    receiver: Receiver<CompletionEvent>,
) -> HostRuntime {
    let embedder = memory_embedder(app, settings, &http, &completions);
    let fibo = fibo_runner(&http, &completions);
    let external = external_runner(&app.state::<AppState>().paths, &completions);
    set_cli_configs(settings.agent_cli_agents.clone());
    let cli_agents = CliAgentRunner::new(completions.clone());
    let has_vision = models.iter().any(|model| model.effective_vision());
    let documents = document_service(&http, models.clone());
    let template = chat_request_template(settings, models, agent_tools());
    let usage_app = app.clone();
    let stats = TokenStats::at(app.state::<AppState>().paths.token_stats_file()).with_listener(
        UsageListener::new(move |input, output, cache| {
            emit_usage(&usage_app, input, output, cache)
        }),
    );
    let client = Arc::new(LlmClient::new(http).with_token_stats(stats));
    let sampler = LlmSampler::new(client.clone(), template.clone());
    install_topic_labeler(
        app,
        Arc::new(LlmSampler::new(client.clone(), template.clone())),
    );
    let mcp = mcp_runner(app, &completions, sampler);
    let delegate = delegate_runner(settings, client.clone(), &template, &completions);
    let code = CodeRunner::new(
        Arc::new(LinuxCodeSandbox::new(&settings.python_mode)),
        completions.clone(),
    );
    let script = ScriptRunner::new(Arc::new(LinuxScriptLauncher::new()), completions.clone());
    let handle = tauri::async_runtime::handle().inner().clone();
    let bridge = LlmBridge::new(client, handle, template);
    bridge.set_mixture_config(settings.agent_mixture.clone());
    let browser = Arc::new(WebviewBrowser::new(app.clone()));
    let alert_app = app.clone();
    let llm = PageAwareLlm::new(bridge, browser, CONTEXT_JS)
        .with_injection_alert(Arc::new(move |line: &str| emit_log(&alert_app, line)));
    let paths = &app.state::<AppState>().paths;
    let mut executor = PageExecutor::new(
        app.clone(),
        completions,
        settings.agent_pointer_mode.clone(),
    )
    .with_vision(has_vision);
    if settings.agent_voice_narration {
        executor = executor.with_narration(Narration::system(paths.clone()));
    }
    let approvals = Approvals::from_paths(paths, settings.agent_auto_allow);
    let mut runtime = AgentRuntime::new(executor, llm, PanelUi::new(app.clone()), receiver)
        .with_approvals(approvals)
        .with_context_compress(settings.agent_context_compress)
        .with_base_prompt(base_prompt())
        .with_run_store(RunStore::at(paths.runs_dir()))
        .with_memory(MemoryStore::at(paths.memory_dir()))
        .with_skills(SkillLibrary::new(
            paths.skills_dir(),
            paths.skill_ledger_file(),
        ))
        .with_default_skills()
        .with_mcp_config(McpConfig::new(paths.mcp_file()))
        .with_mcp(mcp)
        .with_files(FileTools::new(paths, &home_dir()))
        .with_code_runner(code)
        .with_script_runner(script)
        .with_harness(harness_setup(paths, settings))
        .with_delegate(delegate)
        .with_fibo(fibo)
        .with_external(external)
        .with_cli_agents(cli_agents)
        .with_transcriber(Arc::new(system_transcriber()))
        .with_documents(documents)
        .with_shadow(Arc::new(shadow_checkpoints(paths)))
        .with_goals(goal_board(paths))
        .with_hot_bookmarks(HotBookmarks::at(paths.hot_bookmarks_file()))
        .with_scheduler(Scheduler::new(paths.schedules_file(), local_clock()))
        .with_continuation(Continuation {
            auto_continue: settings.agent_auto_continue,
            max_cycles: settings.agent_max_cycles,
        });
    runtime.state.max_steps = settings.agent_max_steps;
    match embedder {
        Some(embedder) => runtime.with_memory_embedder(embedder),
        None => runtime,
    }
}

fn goal_board(paths: &AppPaths) -> GoalBoard {
    GoalBoard::new(GoalStore::new(paths.goals_file()))
        .with_replay(ReplayStore::at(paths.replay_dir()))
}

fn memory_embedder(
    app: &AppHandle,
    settings: &AgentSettings,
    http: &reqwest::Client,
    completions: &Sender<CompletionEvent>,
) -> Option<MemoryEmbedder> {
    let secrets = load_secrets(&app.state::<AppState>().paths);
    let config = EmbeddingConfig::from_settings(settings, &secrets)?;
    Some(MemoryEmbedder {
        http: http.clone(),
        config,
        handle: tauri::async_runtime::handle().inner().clone(),
        completions: completions.clone(),
    })
}

fn mcp_runner(
    app: &AppHandle,
    completions: &Sender<CompletionEvent>,
    sampler: LlmSampler,
) -> McpRunner {
    let paths = app.state::<AppState>().paths.clone();
    if let Err(error) = ensure_default_servers(&paths) {
        emit_log(app, &format!("⚠ {error}"));
    }
    let stdio = StdioPool::new(Arc::new(SamplingHandler::new(Arc::new(sampler))));
    let hub =
        McpHub::new(McpConfig::new(paths.mcp_file()), TokenStore::new(paths)).with_stdio(stdio);
    McpRunner {
        hub: Arc::new(hub),
        handle: tauri::async_runtime::handle().inner().clone(),
        completions: completions.clone(),
    }
}
