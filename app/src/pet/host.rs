use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use agentic_core::diagnostics::log_error;
use agentic_core::pet::placement::Point;
use agentic_core::pet::{PetPrefs, PetState, SizeMode};
use agentic_core::settings::AppPaths;

use super::clock::now_secs;

const PET_LOG_SOURCE: &str = "pet";
const INITIAL_WANDER_SEED: u64 = 0x2545_F491_4F6C_DD1D;

pub struct PetRuntime {
    pub state: PetState,
    pub prefs: PetPrefs,
    pub mode: SizeMode,
    pub drag_origin: Option<Point>,
    pub wander_target: Option<Point>,
    pub wander_seed: u64,
    pub idle_ticks: u32,
    pub facing_left: bool,
    pub visible: bool,
    pub agent_coding: bool,
}

pub struct PetHost {
    inner: Mutex<PetRuntime>,
    state_path: PathBuf,
    prefs_path: PathBuf,
}

impl PetHost {
    pub fn load(paths: &AppPaths) -> Self {
        let state_path = paths.pet_file();
        let prefs_path = paths.pet_prefs_file();
        let prefs = PetPrefs::load(&prefs_path);
        let runtime = PetRuntime {
            state: PetState::load(&state_path, now_secs()),
            mode: initial_mode(&prefs),
            visible: !prefs.hidden,
            agent_coding: false,
            prefs,
            drag_origin: None,
            wander_target: None,
            wander_seed: INITIAL_WANDER_SEED,
            idle_ticks: 0,
            facing_left: false,
        };
        Self {
            inner: Mutex::new(runtime),
            state_path,
            prefs_path,
        }
    }

    pub fn lock(&self) -> MutexGuard<'_, PetRuntime> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn save_state(&self, runtime: &PetRuntime) {
        if let Err(error) = runtime.state.save(&self.state_path) {
            log_error(PET_LOG_SOURCE, &error.to_string());
        }
    }

    pub fn save_prefs(&self, runtime: &PetRuntime) {
        if let Err(error) = runtime.prefs.save(&self.prefs_path) {
            log_error(PET_LOG_SOURCE, &error.to_string());
        }
    }
}

pub fn initial_mode(prefs: &PetPrefs) -> SizeMode {
    if prefs.mini {
        return SizeMode::Mini;
    }
    SizeMode::Idle
}
