use std::path::PathBuf;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use super::error::ParentalError;
use super::pin::PinHash;
use super::session::ParentSession;
use super::store_io::{load_json, save_json};
use crate::file_cache::FileCache;
use crate::settings::AppPaths;

static PROFILE_CACHE: LazyLock<FileCache<ProfileState>> = LazyLock::new(FileCache::new);

pub const PARENTAL_DIR: &str = "parental";
const PROFILES_FILE: &str = "profiles.json";
const PROFILE_NAMESPACES_DIR: &str = "profiles";
const CHILD_DIR: &str = "child";
const MAX_FAILED_PINS: u32 = 5;
const LOCKOUT_SECS: u64 = 300;
pub const SESSION_TTL_SECS: u64 = 600;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProfileKind {
    #[default]
    Parent,
    Child,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct ProfileState {
    pin: Option<PinHash>,
    active: ProfileKind,
    failed_attempts: u32,
    locked_until: u64,
}

#[derive(Debug, Clone)]
pub struct ProfileStore {
    file: PathBuf,
    paths: AppPaths,
}

impl ProfileStore {
    pub fn open(paths: &AppPaths) -> Self {
        Self {
            file: paths.data_dir.join(PARENTAL_DIR).join(PROFILES_FILE),
            paths: paths.clone(),
        }
    }

    pub fn has_pin(&self) -> bool {
        self.load().pin.is_some()
    }

    pub fn active(&self) -> ProfileKind {
        self.load().active
    }

    pub fn namespace_paths(&self, kind: ProfileKind) -> AppPaths {
        match kind {
            ProfileKind::Parent => self.paths.clone(),
            ProfileKind::Child => {
                let root = self
                    .paths
                    .data_dir
                    .join(PROFILE_NAMESPACES_DIR)
                    .join(CHILD_DIR);
                AppPaths::at(&root)
            }
        }
    }

    pub fn active_paths(&self) -> AppPaths {
        self.namespace_paths(self.active())
    }

    pub fn set_initial_pin(&self, pin: &str) -> Result<(), ParentalError> {
        let mut state = self.load();
        if state.pin.is_some() {
            return Err(ParentalError::PinAlreadySet);
        }
        state.pin = Some(PinHash::create(pin)?);
        self.save(&state)
    }

    pub fn change_pin(
        &self,
        session: &ParentSession,
        now: u64,
        new_pin: &str,
    ) -> Result<(), ParentalError> {
        session.ensure_valid(now)?;
        let mut state = self.load();
        state.pin = Some(PinHash::create(new_pin)?);
        self.save(&state)
    }

    pub fn switch_to_child(&self) -> Result<(), ParentalError> {
        let mut state = self.load();
        if state.pin.is_none() {
            return Err(ParentalError::NoPinSet);
        }
        state.active = ProfileKind::Child;
        self.save(&state)
    }

    pub fn switch_to_parent(&self, pin: &str, now: u64) -> Result<ParentSession, ParentalError> {
        let mut state = self.load();
        let Some(stored) = state.pin.clone() else {
            return Err(ParentalError::NoPinSet);
        };
        if state.locked_until > now {
            return Err(ParentalError::LockedOut {
                until: state.locked_until,
            });
        }
        if !stored.verify(pin) {
            self.register_failure(&mut state, now)?;
            return Err(ParentalError::WrongPin);
        }
        state.failed_attempts = 0;
        state.locked_until = 0;
        state.active = ProfileKind::Parent;
        self.save(&state)?;
        Ok(ParentSession::new(now + SESSION_TTL_SECS))
    }

    pub fn resume_parent(&self, session: &ParentSession, now: u64) -> Result<(), ParentalError> {
        session.ensure_valid(now)?;
        let mut state = self.load();
        state.active = ProfileKind::Parent;
        self.save(&state)
    }

    pub fn verify_for_session(&self, pin: &str, now: u64) -> Result<ParentSession, ParentalError> {
        let active = self.active();
        let session = self.switch_to_parent(pin, now)?;
        if active == ProfileKind::Child {
            self.switch_to_child()?;
        }
        Ok(session)
    }

    fn register_failure(&self, state: &mut ProfileState, now: u64) -> Result<(), ParentalError> {
        state.failed_attempts += 1;
        if state.failed_attempts >= MAX_FAILED_PINS {
            state.failed_attempts = 0;
            state.locked_until = now + LOCKOUT_SECS;
        }
        self.save(state)
    }

    fn load(&self) -> ProfileState {
        PROFILE_CACHE.get_or_load(&self.file, || load_json(&self.file))
    }

    fn save(&self, state: &ProfileState) -> Result<(), ParentalError> {
        save_json(&self.file, state)
    }
}
