use agentic_core::profiles::{AgentProfile, AgentProfileKind, AgentProfileStore, ProfileError};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::panel_ui::emit;
use crate::state::AppState;

const LIST_OP: &str = "listProfiles";
const SWITCH_OP: &str = "switchProfile";
const CREATE_OP: &str = "createProfile";
const RENAME_OP: &str = "renameProfile";
const DELETE_OP: &str = "deleteProfile";
const PROFILES_EVENT: &str = "profiles";
const ID_KEY: &str = "id";
const NAME_KEY: &str = "name";
const KIND_KEY: &str = "kind";
const NO_SESSION_CLOCK: u64 = 0;
const INVALID_KIND: &str = "unknown profile kind";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    let store = AgentProfileStore::open(&app.state::<AppState>().paths);
    let Some(outcome) = run(&store, op, payload) else {
        return false;
    };
    let result = match outcome {
        Ok(()) => listing(&store),
        Err(error) => json!({"ok": false, "error": error}),
    };
    emit(app, PROFILES_EVENT, result);
    true
}

fn run(store: &AgentProfileStore, op: &str, payload: &Value) -> Option<Result<(), String>> {
    let id = payload[ID_KEY].as_str().unwrap_or_default();
    let name = payload[NAME_KEY].as_str().unwrap_or_default();
    let outcome = match op {
        LIST_OP => Ok(()),
        SWITCH_OP => store
            .switch_to(id, None, NO_SESSION_CLOCK)
            .map(|_| ())
            .map_err(describe),
        CREATE_OP => create(store, id, name, &payload[KIND_KEY]),
        RENAME_OP => store.rename(id, name).map(|_| ()).map_err(describe),
        DELETE_OP => store.delete(id).map_err(describe),
        _ => return None,
    };
    Some(outcome)
}

fn create(store: &AgentProfileStore, id: &str, name: &str, kind: &Value) -> Result<(), String> {
    let kind: AgentProfileKind =
        serde_json::from_value(kind.clone()).map_err(|_| INVALID_KIND.to_string())?;
    let profile = AgentProfile::new(id, name, kind).map_err(describe)?;
    store.create(profile).map(|_| ()).map_err(describe)
}

fn listing(store: &AgentProfileStore) -> Value {
    let active = store.active().map(|profile| profile.id);
    json!({"ok": true, "profiles": store.list(), "active": active})
}

fn describe(error: ProfileError) -> String {
    error.to_string()
}
