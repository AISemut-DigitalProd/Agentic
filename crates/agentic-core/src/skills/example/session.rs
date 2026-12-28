use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde::Serialize;
use serde_json::Value;

use super::carry::CarriedEvents;
use super::event::Recording;
use super::learn::learn_from_recording;
use crate::agent::LlmPort;
use crate::skills::library::SkillLibrary;

pub const ALREADY_RECORDING: &str = "Perekaman contoh sedang berjalan";
pub const STILL_LEARNING: &str = "Rekaman sebelumnya masih dipelajari";
pub const NO_RECORDING_RUNNING: &str = "Tidak ada perekaman yang berjalan";
pub const EMPTY_SCRIPT_RESULT: &str = "Halaman tidak mengembalikan rekaman";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RecorderPhase {
    Idle,
    Recording,
    Learning,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LearnedExample {
    pub name: String,
    pub path: PathBuf,
}

#[derive(Debug)]
pub struct RecorderSession {
    phase: Mutex<RecorderPhase>,
    carried: CarriedEvents,
}

impl Default for RecorderSession {
    fn default() -> Self {
        Self {
            phase: Mutex::new(RecorderPhase::Idle),
            carried: CarriedEvents::default(),
        }
    }
}

impl RecorderSession {
    pub fn phase(&self) -> RecorderPhase {
        *self.lock()
    }

    pub fn begin(&self) -> Result<(), String> {
        let mut phase = self.lock();
        match *phase {
            RecorderPhase::Idle => {
                *phase = RecorderPhase::Recording;
                self.carried.clear();
                Ok(())
            }
            RecorderPhase::Recording => Err(ALREADY_RECORDING.to_string()),
            RecorderPhase::Learning => Err(STILL_LEARNING.to_string()),
        }
    }

    pub fn finish_recording(&self, raw: &Value) -> Result<Recording, String> {
        let mut phase = self.lock();
        if *phase != RecorderPhase::Recording {
            return Err(NO_RECORDING_RUNNING.to_string());
        }
        let merged = self.carried.merged_with(raw);
        self.carried.clear();
        match parse_script_result(&merged) {
            Ok(recording) => {
                *phase = RecorderPhase::Learning;
                Ok(recording)
            }
            Err(error) => {
                *phase = RecorderPhase::Idle;
                Err(error)
            }
        }
    }

    pub fn abort(&self) {
        *self.lock() = RecorderPhase::Idle;
        self.carried.clear();
    }

    pub fn carry_page_events(&self, raw: &Value) {
        if self.phase() == RecorderPhase::Recording {
            self.carried.absorb_script_result(raw);
        }
    }

    pub fn note_navigation(&self, url: &str) {
        if self.phase() == RecorderPhase::Recording {
            self.carried.push_navigation(url);
        }
    }

    fn lock(&self) -> MutexGuard<'_, RecorderPhase> {
        self.phase.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

pub fn parse_script_result(raw: &Value) -> Result<Recording, String> {
    let text = raw
        .as_str()
        .filter(|text| !text.is_empty())
        .ok_or(EMPTY_SCRIPT_RESULT)?;
    let json: Value = serde_json::from_str(text).map_err(|error| error.to_string())?;
    Recording::from_json(&json)
}

pub fn learn_example<L: LlmPort + ?Sized>(
    llm: &L,
    library: &SkillLibrary,
    recording: &Recording,
) -> Result<LearnedExample, String> {
    let path = learn_from_recording(llm, library, recording)?;
    let name = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default();
    Ok(LearnedExample { name, path })
}
