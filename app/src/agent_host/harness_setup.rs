use agentic_core::agent::HarnessSetup;
use agentic_core::external::{find_opencli_binary, find_paperbanana_root, paperbanana_roots};
use agentic_core::fibo::FiboAccess;
use agentic_core::harness::PreflightReport;
use agentic_core::settings::{AgentSettings, AppPaths, home_dir, normalize_orchestration_mode};
use agentic_core::vector::{cli_search_dirs, detect_vector_clis};

const WORKER_LABELS_SHOWN: usize = 4;

pub fn harness_setup(paths: &AppPaths, settings: &AgentSettings) -> HarnessSetup {
    HarnessSetup {
        library: paths.harness_library_file(),
        preflight: preflight_report(paths, settings),
    }
}

fn preflight_report(paths: &AppPaths, settings: &AgentSettings) -> PreflightReport {
    PreflightReport {
        models_count: settings.models.len(),
        orchestration_mode: normalize_orchestration_mode(&settings.agent_orchestration_mode).into(),
        orchestrator_label: settings.orchestrator_label(),
        worker_labels: settings
            .worker_models(None, 0)
            .iter()
            .take(WORKER_LABELS_SHOWN)
            .map(|model| model.label.clone())
            .collect(),
        python_sandbox: format!(
            "offline (Python stdlib only, mode={})",
            settings.python_mode
        ),
        vector_clis: detect_vector_clis()
            .into_iter()
            .map(|(name, _)| name.to_string())
            .collect(),
        fibo_available: FiboAccess::from_env().is_some(),
        opencli_available: find_opencli_binary(&cli_search_dirs()).is_some(),
        paperbanana_available: find_paperbanana_root(&paperbanana_roots(
            &home_dir(),
            &paths.data_dir,
        ))
        .is_some(),
        ..PreflightReport::default()
    }
}
