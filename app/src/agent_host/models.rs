use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender};

use agentic_core::agent::{
    AgentRuntime, CodeRunner, CompletionEvent, Continuation, LlmBridge, PageAwareLlm, ScriptRunner,
};
use agentic_core::approval::Approvals;
use agentic_core::checkpoint::RunStore;
use agentic_core::cli_agents::{CliAgentRunner, set_cli_configs};
use agentic_core::context_files::SiteNotes;
use agentic_core::files::FileTools;
use agentic_core::hot_bookmarks::HotBookmarks;
use agentic_core::llm::{KeyPoolSet, LlmClient, ModelSpec, SavingPolicy};
use agentic_core::mcp::{LlmSampler, McpConfig};
use agentic_core::memory::{MemoryStore, PersonaStore};
use agentic_core::profiles::multi_bot::default_multi_bot_dir;
use agentic_core::prompt::base_prompt;
use agentic_core::settings::{AgentSettings, chat_request_template, home_dir, load_secrets};
use agentic_core::skills::SkillLibrary;
use agentic_core::tools::agent_tools;
use agentic_core::usage::{TokenStats, UsageListener};
use agentic_linux::audio::system_transcriber;
use agentic_linux::code::LinuxCodeSandbox;
use agentic_linux::script::LinuxScriptLauncher;
use tauri::{AppHandle, Manager};

use super::automation_setup::{attach_automation, automation_scheduler};
use super::delegate_setup::delegate_runner;
use super::documents_setup::document_service;
use super::harness_setup::harness_setup;
use super::integrations_setup::{external_runner, fibo_runner};
use super::local_clock::local_clock;
use super::narration::Narration;
use super::panel_ui::{emit_log, emit_usage};
use super::replay_setup::replay_recorder;
use super::runtime_extras::attach_extras;
use super::runtime_services::{goal_board, mcp_runner, memory_embedder};
use super::shadow_setup::shadow_checkpoints;
use super::smart_setup::smart_approval;
use super::title_flow::install_title_sampler;
use super::{AgentHost, HostRuntime, PageExecutor, PanelUi};
use crate::bridge::CONTEXT_JS;
use crate::browser_backends::RouterBrowser;
use crate::state::AppState;
use crate::tabs::install_topic_labeler;

pub(super) struct BuildInputs {
    pub http: reqwest::Client,
    pub models: Vec<ModelSpec>,
    pub policy: SavingPolicy,
}

pub(super) fn build_runtime(
    app: &AppHandle,
    settings: &AgentSettings,
    inputs: BuildInputs,
    completions: Sender<CompletionEvent>,
    receiver: Receiver<CompletionEvent>,
) -> HostRuntime {
    let BuildInputs {
        http,
        models,
        policy,
    } = inputs;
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
    let pools = KeyPoolSet::for_models(
        &settings.agent_key_pool,
        &load_secrets(&app.state::<AppState>().paths),
        &template.models,
    );
    let client = Arc::new(
        LlmClient::new(http)
            .with_token_stats(stats)
            .with_key_pools(pools),
    );
    let sampler = LlmSampler::new(client.clone(), template.clone());
    install_topic_labeler(
        app,
        Arc::new(LlmSampler::new(client.clone(), template.clone())),
    );
    install_title_sampler(
        app,
        Arc::new(LlmSampler::new(client.clone(), template.clone())),
    );
    let mcp = mcp_runner(app, settings, &completions, sampler);
    let smart = smart_approval(settings, &client, &template);
    let delegate = delegate_runner(settings, client.clone(), &template, &completions);
    let code = CodeRunner::new(
        Arc::new(LinuxCodeSandbox::new(&settings.python_mode)),
        completions.clone(),
    );
    let script = ScriptRunner::new(Arc::new(LinuxScriptLauncher::new()), completions.clone());
    let handle = tauri::async_runtime::handle().inner().clone();
    let tracker = app.state::<AgentHost>().llm_services().tracker();
    let bridge = LlmBridge::new(client, handle, template).with_savings_tracker(tracker);
    bridge.set_saving_policy(policy);
    bridge.set_mixture_config(settings.agent_mixture.clone());
    let browser = Arc::new(RouterBrowser::new(app.clone()));
    let alert_app = app.clone();
    let paths = &app.state::<AppState>().paths;
    let llm = PageAwareLlm::new(bridge, browser, CONTEXT_JS)
        .with_injection_alert(Arc::new(move |line: &str| emit_log(&alert_app, line)))
        .with_site_notes(SiteNotes::new(paths.site_notes_dir()));
    let executor = PageExecutor::new(
        app.clone(),
        completions,
        settings.agent_pointer_mode.clone(),
    )
    .with_vision(has_vision)
    .with_narration(Narration::system(paths.clone()));
    let approvals = Approvals::from_paths(paths, settings.agent_auto_allow);
    let persona_block = PersonaStore::new(default_multi_bot_dir(&paths.data_dir).join("personas"))
        .render_prompt_block("mochi-main");
    let full_prompt = format!("{}\n\n{persona_block}", base_prompt());
    let runtime = AgentRuntime::new(executor, llm, PanelUi::new(app.clone()), receiver)
        .with_approvals(approvals)
        .with_clock(local_clock())
        .with_context_compress(settings.agent_context_compress)
        .with_base_prompt(full_prompt)
        .with_run_store(RunStore::at(paths.runs_dir()))
        .with_memory(MemoryStore::at(paths.memory_dir()))
        .with_skills(SkillLibrary::new(
            paths.skills_dir(),
            paths.skill_ledger_file(),
        ))
        .with_default_skills()
        .with_mcp_config(McpConfig::new(paths.mcp_file()))
        .with_mcp(mcp)
        .with_files({
            let mut ft = FileTools::new(paths, &home_dir());
            let configured = settings.ide_workspace_dir.trim();
            if !configured.is_empty() {
                let dir = std::path::PathBuf::from(configured);
                if dir.is_dir() {
                    ft.workspace = dir;
                }
            }
            ft
        })
        .with_code_runner(code)
        .with_script_runner(script)
        .with_harness(harness_setup(paths, settings))
        .with_delegate(delegate)
        .with_fibo(fibo)
        .with_external(external)
        .with_cli_agents(cli_agents)
        .with_transcriber(Arc::new(system_transcriber(&settings.whisper_model)))
        .with_documents(documents)
        .with_shadow(Arc::new(shadow_checkpoints(paths)))
        .with_goals(goal_board(paths))
        .with_replay(replay_recorder(app, paths))
        .with_parental(app.state::<AppState>().parental.clone())
        .with_hot_bookmarks(HotBookmarks::at(paths.hot_bookmarks_file()))
        .with_scheduler(automation_scheduler(paths))
        .with_continuation(Continuation {
            auto_continue: settings.agent_auto_continue,
            max_cycles: settings.agent_max_cycles,
        });
    let mut runtime = attach_automation(runtime, app, paths, settings);
    runtime.state.max_steps = settings.agent_max_steps;
    let runtime = match embedder {
        Some(embedder) => runtime.with_memory_embedder(embedder),
        None => runtime,
    };
    let runtime = match smart {
        Some(smart) => runtime.with_smart_approval(smart),
        None => runtime,
    };
    attach_extras(app, settings, runtime)
}
