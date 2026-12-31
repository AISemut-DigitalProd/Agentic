use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::port::{BackgroundProcess, ProcessLauncher, ProcessState};

pub const MAX_BACKGROUND_PROCESSES: usize = 4;
const HANDLE_PREFIX: &str = "proc-";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessStatus {
    Running,
    Exited(Option<i32>),
    Killed,
}

impl ProcessStatus {
    pub fn describe(self) -> String {
        match self {
            Self::Running => "running".to_string(),
            Self::Exited(Some(code)) => format!("exited with code {code}"),
            Self::Exited(None) => "terminated by a signal".to_string(),
            Self::Killed => "killed on request".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessSummary {
    pub handle: String,
    pub command: String,
    pub status: ProcessStatus,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessReport {
    pub summary: ProcessSummary,
    pub output: String,
}

struct Entry {
    handle: String,
    command: String,
    process: Box<dyn BackgroundProcess>,
    killed: bool,
}

impl Entry {
    fn status(&mut self) -> ProcessStatus {
        if self.killed {
            return ProcessStatus::Killed;
        }
        match self.process.state() {
            ProcessState::Running => ProcessStatus::Running,
            ProcessState::Exited(code) => ProcessStatus::Exited(code),
        }
    }

    fn summary(&mut self) -> ProcessSummary {
        ProcessSummary {
            handle: self.handle.clone(),
            command: self.command.clone(),
            status: self.status(),
        }
    }

    fn report(&mut self) -> ProcessReport {
        let output = self.process.read_new_output();
        ProcessReport {
            summary: self.summary(),
            output,
        }
    }
}

#[derive(Default)]
struct Entries {
    next_serial: u32,
    items: Vec<Entry>,
}

#[derive(Clone)]
pub struct ProcessRegistry {
    launcher: Arc<dyn ProcessLauncher>,
    entries: Arc<Mutex<Entries>>,
}

impl ProcessRegistry {
    pub fn new(launcher: Arc<dyn ProcessLauncher>) -> Self {
        Self {
            launcher,
            entries: Arc::default(),
        }
    }

    pub fn start(&self, command: &str, work_dir: PathBuf) -> Result<String, String> {
        let mut entries = self.lock();
        if entries.items.len() >= MAX_BACKGROUND_PROCESSES {
            return Err(format!(
                "At most {MAX_BACKGROUND_PROCESSES} background processes can run at once. Kill one first."
            ));
        }
        let process = self.launcher.launch(command, work_dir)?;
        entries.next_serial += 1;
        let handle = format!("{HANDLE_PREFIX}{}", entries.next_serial);
        entries.items.push(Entry {
            handle: handle.clone(),
            command: command.to_string(),
            process,
            killed: false,
        });
        Ok(handle)
    }

    pub fn poll(&self, handle: &str) -> Result<ProcessReport, String> {
        self.with_entry(handle, Entry::report)
    }

    pub fn kill(&self, handle: &str) -> Result<ProcessReport, String> {
        self.with_entry(handle, |entry| {
            if entry.status() == ProcessStatus::Running {
                entry.process.kill();
                entry.killed = true;
            }
            entry.report()
        })
    }

    pub fn list(&self) -> Vec<ProcessSummary> {
        self.lock().items.iter_mut().map(Entry::summary).collect()
    }

    pub fn kill_all(&self) {
        let drained = std::mem::take(&mut self.lock().items);
        for mut entry in drained.into_iter().filter(|entry| !entry.killed) {
            entry.process.kill();
        }
    }

    fn with_entry<T>(
        &self,
        handle: &str,
        action: impl FnOnce(&mut Entry) -> T,
    ) -> Result<T, String> {
        let mut entries = self.lock();
        entries
            .items
            .iter_mut()
            .find(|entry| entry.handle == handle)
            .map(action)
            .ok_or_else(|| format!("No background process has the handle {handle}."))
    }

    fn lock(&self) -> MutexGuard<'_, Entries> {
        self.entries.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
