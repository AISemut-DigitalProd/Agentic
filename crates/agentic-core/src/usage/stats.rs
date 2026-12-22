use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use super::calendar::civil_date;
use super::listener::UsageListener;
use crate::checkpoint::unix_seconds;
use crate::diagnostics::{log_ai_error, path_error};
use crate::settings::write_private;

pub const STATS_SAVE_STAGE: &str = "usage.stats";

static STATS_WRITE: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Counter {
    pub input: u64,
    pub output: u64,
    pub cache: u64,
    pub calls: u64,
}

impl Counter {
    fn add(&mut self, input: u64, output: u64, cache: u64) {
        self.input += input;
        self.output += output;
        self.cache += cache;
        self.calls += 1;
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Stats {
    pub input: u64,
    pub output: u64,
    pub cache: u64,
    pub calls: u64,
    pub days: BTreeMap<String, Counter>,
    pub models: BTreeMap<String, Counter>,
}

#[derive(Debug, Clone, Default)]
pub struct TokenStats {
    path: Option<PathBuf>,
    listener: Option<UsageListener>,
}

impl TokenStats {
    pub fn at(path: PathBuf) -> Self {
        Self {
            path: Some(path),
            listener: None,
        }
    }

    pub fn with_listener(mut self, listener: UsageListener) -> Self {
        self.listener = Some(listener);
        self
    }

    pub fn load(&self) -> Stats {
        self.path
            .as_ref()
            .and_then(|path| fs::read_to_string(path).ok())
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn record(&self, model: &str, input: u64, output: u64, cache: u64) {
        if let Some(listener) = &self.listener {
            listener.notify(input, output, cache);
        }
        let Some(path) = &self.path else {
            return;
        };
        let Ok(_guard) = STATS_WRITE.lock() else {
            return;
        };
        let mut stats = self.load();
        stats.input += input;
        stats.output += output;
        stats.cache += cache;
        stats.calls += 1;
        let today = civil_date(unix_seconds());
        stats
            .days
            .entry(today)
            .or_default()
            .add(input, output, cache);
        stats
            .models
            .entry(model.to_string())
            .or_default()
            .add(input, output, cache);
        if let Some(parent) = path.parent()
            && let Err(error) = fs::create_dir_all(parent)
        {
            log_ai_error(STATS_SAVE_STAGE, &path_error(path, &error));
        }
        let text = match serde_json::to_string_pretty(&stats) {
            Ok(text) => text,
            Err(error) => {
                log_ai_error(STATS_SAVE_STAGE, &path_error(path, &error));
                return;
            }
        };
        if let Err(error) = write_private(path, &text) {
            log_ai_error(STATS_SAVE_STAGE, &path_error(path, &error));
        }
    }
}
