use std::sync::mpsc::Sender;

use agentic_core::agent::CompletionEvent;
use agentic_core::external::{ExternalRunner, paperbanana_roots};
use agentic_core::fibo::{FiboAccess, FiboRunner};
use agentic_core::settings::{AppPaths, home_dir};
use agentic_core::vector::cli_search_dirs;

pub fn fibo_runner(http: &reqwest::Client, completions: &Sender<CompletionEvent>) -> FiboRunner {
    FiboRunner {
        http: http.clone(),
        access: FiboAccess::from_env(),
        handle: tauri::async_runtime::handle().inner().clone(),
        completions: completions.clone(),
    }
}

pub fn external_runner(paths: &AppPaths, completions: &Sender<CompletionEvent>) -> ExternalRunner {
    ExternalRunner {
        completions: completions.clone(),
        opencli_dirs: cli_search_dirs(),
        paperbanana_roots: paperbanana_roots(&home_dir(), &paths.data_dir),
    }
}
