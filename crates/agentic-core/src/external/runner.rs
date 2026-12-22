use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::time::Instant;

use super::opencli::{
    OPENCLI_INSTALL_HINT, find_opencli_binary, opencli_observation, run_opencli_with_bin,
};
use super::paperbanana::{find_paperbanana_root, run_paperbanana_with_root};
use super::paperbanana_request::PaperBananaRequest;
use crate::agent::CompletionEvent;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaperBananaJob {
    pub title: String,
    pub caption: String,
    pub slug: String,
    pub png_path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaperBananaOutcome {
    pub job: PaperBananaJob,
    pub result: Result<Vec<PathBuf>, String>,
}

#[derive(Debug, Clone)]
pub struct ExternalRunner {
    pub completions: Sender<CompletionEvent>,
    pub opencli_dirs: Vec<PathBuf>,
    pub paperbanana_roots: Vec<PathBuf>,
}

pub(super) fn run_in_background(job: impl FnOnce() + Send + 'static) {
    match tokio::runtime::Handle::try_current() {
        Ok(handle) => drop(handle.spawn_blocking(job)),
        Err(_) => drop(std::thread::spawn(job)),
    }
}

impl ExternalRunner {
    pub fn opencli_available(&self) -> bool {
        find_opencli_binary(&self.opencli_dirs).is_some()
    }

    pub fn paperbanana_available(&self) -> bool {
        find_paperbanana_root(&self.paperbanana_roots).is_some()
    }

    pub fn spawn_opencli(&self, args: Vec<String>, timeout_secs: u64) {
        let binary = find_opencli_binary(&self.opencli_dirs);
        let completions = self.completions.clone();
        run_in_background(move || {
            let result = match binary {
                Some(bin) => run_opencli_with_bin(&bin, &args, timeout_secs),
                None => Err(OPENCLI_INSTALL_HINT.to_string()),
            };
            let observation = opencli_observation(&args.join(" "), result, Instant::now());
            let _ = completions.send(CompletionEvent::Observation(observation));
        });
    }

    pub fn spawn_paperbanana(
        &self,
        job: PaperBananaJob,
        request: PaperBananaRequest,
        timeout_secs: u64,
    ) {
        let root = find_paperbanana_root(&self.paperbanana_roots);
        let completions = self.completions.clone();
        run_in_background(move || {
            let result =
                run_paperbanana_with_root(root.as_deref(), &request, &job.png_path, timeout_secs);
            let _ = completions.send(CompletionEvent::PaperBanana(PaperBananaOutcome {
                job,
                result,
            }));
        });
    }
}
