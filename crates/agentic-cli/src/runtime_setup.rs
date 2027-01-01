use std::sync::{Arc, mpsc};

use agentic_core::agent::{
    AgentRuntime, CodeRunner, Continuation, HookSetup, LlmPort, SmartApproval,
};
use agentic_core::approval::Approvals;
use agentic_core::background_process::ProcessRegistry;
use agentic_core::checkpoint::RunStore;
use agentic_core::files::FileTools;
use agentic_core::memory::MemoryStore;
use agentic_core::net::WebCaches;
use agentic_core::project_trust::{ProjectGate, ProjectTrust};
use agentic_core::settings::{AgentSettings, AppPaths, home_dir};
use agentic_core::shell_hooks::load_shell_hooks_with_project;
use agentic_core::skills::SkillLibrary;
use agentic_linux::script::LinuxProcessLauncher;
use tokio::runtime::Handle;

use crate::documents_setup::document_service;
use crate::drive::headless_prompt;
use crate::headless_executor::HeadlessExecutor;
use crate::stderr_ui::StderrUi;

const PROMPT_GAP: &str = "\n\n";

pub(crate) type HeadlessRuntime<L> = AgentRuntime<HeadlessExecutor, L, StderrUi>;

fn skill_library(paths: &AppPaths) -> SkillLibrary {
    let library = SkillLibrary::new(paths.skills_dir(), paths.skill_ledger_file());
    library.ensure_default_skills();
    library
}

fn project_gate(paths: &AppPaths) -> Option<ProjectGate> {
    let folder = std::env::current_dir().ok()?;
    let gate = ProjectGate::resolve(&ProjectTrust::for_paths(paths), &folder);
    if let Some(notice) = gate.notice() {
        eprintln!("{notice}");
    }
    Some(gate)
}

fn base_prompt(settings: &AgentSettings, gate: Option<&ProjectGate>) -> String {
    let base = headless_prompt(&settings.models);
    match gate.and_then(ProjectGate::context_block) {
        Some(block) => format!("{base}{PROMPT_GAP}{block}"),
        None => base,
    }
}

fn process_registry() -> ProcessRegistry {
    ProcessRegistry::new(Arc::new(LinuxProcessLauncher::new()))
}

pub(crate) fn build_runtime<L: LlmPort>(
    llm: L,
    paths: &AppPaths,
    settings: &AgentSettings,
    yes: bool,
    smart: Option<SmartApproval>,
) -> HeadlessRuntime<L> {
    let (sender, receiver) = mpsc::channel();
    let code_runner = CodeRunner::new(
        Arc::new(agentic_linux::code::LinuxCodeSandbox::new(
            &settings.python_mode,
        )),
        sender,
    );
    let executor = HeadlessExecutor::new(
        Handle::try_current().ok(),
        Arc::new(WebCaches::for_paths(paths)),
    );
    let gate = project_gate(paths);
    let mut runtime = AgentRuntime::new(executor, llm, StderrUi, receiver)
        .with_approvals(Approvals::from_paths(paths, yes).headless())
        .with_context_compress(settings.agent_context_compress)
        .with_base_prompt(base_prompt(settings, gate.as_ref()))
        .with_run_store(RunStore::at(paths.runs_dir()))
        .with_memory(MemoryStore::at(paths.memory_dir()))
        .with_skills(skill_library(paths))
        .with_files(FileTools::new(paths, &home_dir()))
        .with_code_runner(code_runner)
        .with_process_registry(process_registry())
        .with_continuation(Continuation {
            auto_continue: settings.agent_auto_continue,
            max_cycles: settings.agent_max_cycles,
        });
    let project_hooks = gate.as_ref().and_then(ProjectGate::hooks_file);
    if let Some(hooks) = load_shell_hooks_with_project(paths, project_hooks.as_deref()) {
        runtime = runtime.with_shell_hooks(HookSetup {
            hooks,
            cwd: paths.workspace_dir(),
        });
    }
    if let Some(smart) = smart {
        runtime = runtime.with_smart_approval(smart);
    }
    if let Ok(handle) = Handle::try_current() {
        runtime = runtime.with_documents(document_service(handle, settings.models.clone()));
    }
    runtime.state.max_steps = settings.agent_max_steps;
    runtime
}
