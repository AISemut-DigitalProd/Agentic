use std::sync::mpsc::Sender;

use agentic_core::agent::CompletionEvent;
use agentic_core::fibo::{FiboAccess, FiboRunner};

pub fn fibo_runner(http: &reqwest::Client, completions: &Sender<CompletionEvent>) -> FiboRunner {
    FiboRunner {
        http: http.clone(),
        access: FiboAccess::from_env(),
        handle: tauri::async_runtime::handle().inner().clone(),
        completions: completions.clone(),
    }
}
